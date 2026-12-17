// One room coordinator for direct and relayed clients. Keep v3 rooms isolated for existing installs.
import { DurableObject } from "cloudflare:workers";
export default {
  async fetch(request, env) {
    if (new URL(request.url).pathname !== "/api/sea")
      return new Response("Laguna", { status: 404 });
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket")
      return Response.json({
        game: "Laguna",
        version: 4,
        slots: 15,
        legacy: 3,
      });
    if (request.headers.has("Origin"))
      return new Response("Native clients only", { status: 403 });
    return env.LOBBY.getByName("laguna-v3").fetch(request);
  },
};
const clamp = (n, lo, hi) =>
  Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : 0;
const valid = (v, n) =>
  Array.isArray(v) && v.length === n && v.every(Number.isFinite);
const round = (n) => Math.round(n * 1000) / 1000;
const pool = ["BAY01", "BAY02", "BAY03"];
function send(ws, payload) {
  if (ws.readyState !== 1) return;
  try {
    ws.send(typeof payload === "string" ? payload : JSON.stringify(payload));
  } catch {
    try {
      ws.close(4001, "send");
    } catch {}
  }
}
// Score once, at crossing of the plane of the first buoy. Gravity is shared with play.rs.
function target(o, v, k) {
  if (v[0] < 0.01) return null;
  for (const [i, [x, z]] of [
    [-0.1, 17],
    [2.5, 20],
    [4.8, 24.5],
  ].entries()) {
    const t = (x - o[0]) / v[0];
    if (t <= 0 || t > 3.25 || o[0] > -1.9) continue;
    const d = Math.hypot(
      o[2] + v[2] * t - z,
      o[1] + v[1] * t - 4.905 * t * t - 1.15,
    );
    if (d <= 0.86)
      return {
        i,
        t,
        points: (d < 0.24 ? 5 : d < 0.54 ? 3 : 1) + (k === 1 ? 1 : 0),
      };
  }
  return null;
}
export class Archipelago extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.rooms = new Map();
    this.clients = 0;
  }
  room(key, code, legacy) {
    if (this.rooms.has(key)) return this.rooms.get(key);
    if (this.rooms.size >= 18) return null;
    const r = {
      key,
      code,
      players: new Map(),
      waiting: [],
      legacy,
      cap: legacy ? 8 : 15,
      boat: [9, -11, 2.36, 0],
      beat: 0,
    };
    this.rooms.set(key, r);
    r.loop = setInterval(() => {
      const now = Date.now();
      for (const e of [...r.players.values(), ...r.waiting]) {
        if (now - e.time > 8500 || e.ws.readyState !== 1) {
          e.done();
          continue;
        }
        if (e.pending.length)
          e.pending = e.pending.filter((h) => {
            if (now < h.at) return true;
            e.p.score += h.points;
            return false;
          });
      }
      if (!r.players.size) return;
      const fields = JSON.stringify({
        room: r.code,
        boat: r.boat,
        players: Array.from(r.players.values(), (e) => e.p),
      });
      for (const e of r.players.values()) {
        send(
          e.ws,
          '{"t":"world","id":"' +
            e.p.id +
            '","echo":' +
            e.echo +
            "," +
            fields.slice(1),
        );
      }
      if (++r.beat % 15 === 0) this.positions(r);
    }, 66);
    return r;
  }
  positions(r) {
    r.waiting.forEach((e, i) =>
      send(e.ws, { t: "queue", room: r.code, position: i + 1 }),
    );
  }
  leave(r, e) {
    if (!r || !e) return;
    const idx = r.waiting.indexOf(e);
    if (idx >= 0) r.waiting.splice(idx, 1);
    if (r.players.delete(e.p.id) && e.p.seat === 0) r.boat[3] = 0;
    while (r.players.size < r.cap && r.waiting.length) {
      const next = r.waiting.shift();
      if (next.ws.readyState === 1 && Date.now() - next.time < 8500)
        r.players.set(next.p.id, next);
    }
    this.positions(r);
    if (!r.players.size && !r.waiting.length) {
      clearInterval(r.loop);
      this.rooms.delete(r.key);
    }
  }
  async fetch() {
    if (this.clients >= 96) return new Response("busy", { status: 503 });
    const [client, ws] = Object.values(new WebSocketPair());
    ws.accept();
    this.clients++;
    let r,
      entry,
      closed = false,
      count = 0,
      mark = 0;
    const done = () => {
      if (closed) return;
      closed = true;
      clearTimeout(timer);
      this.clients--;
      this.leave(r, entry);
      try {
        ws.close(1000, "done");
      } catch {}
    };
    const timer = setTimeout(() => {
      if (!entry) done();
    }, 6500);
    ws.addEventListener("close", done);
    ws.addEventListener("error", done);
    ws.addEventListener("message", ({ data }) => {
      if (closed || ws.readyState !== 1) return;
      const now = Date.now();
      if (now - mark > 1000) {
        mark = now;
        count = 0;
      }
      if (typeof data !== "string" || data.length > 1024 || ++count > 42)
        return done();
      let m;
      try {
        m = JSON.parse(data);
      } catch {
        return done();
      }
      if (!m || typeof m !== "object") return;
      if (!entry) {
        if (
          m.t !== "join" ||
          ![3, 4].includes(m.v) ||
          typeof m.name !== "string" ||
          typeof m.room !== "string" ||
          !/^[A-Z0-9]{3,14}$/.test(m.room)
        )
          return done();
        const name = Array.from(m.name.replace(/[^\p{L}\p{N} _-]/gu, "").trim())
          .slice(0, 16)
          .join("");
        if (!name) return done();
        const old = m.v === 3;
        let code = m.room;
        if (!old && m.auto === true) {
          // Consolidate players, open the next bay only when all prior ones are full.
          const bays = pool.map((code) => ({
            code,
            count: this.rooms.get("4:" + code)?.players.size || 0,
            q: this.rooms.get("4:" + code)?.waiting.length || 0,
          }));
          code = (
            bays
              .filter((b) => b.count < 15)
              .sort((a, b) => b.count - a.count)[0] ||
            bays.sort((a, b) => a.q - b.q)[0]
          ).code;
        }
        r = this.room(m.v + ":" + code, code, old);
        if (
          !r ||
          (r.players.size >= r.cap && (old || r.waiting.length >= 20))
        ) {
          send(ws, { t: "full" });
          return done();
        }
        const p = {
          id: crypto.randomUUID().slice(0, 12),
          name,
          ping: 0,
          a: 5,
          seat: -1,
          body: [-1.83, 1.91, 2, 0, 0, 0, 0, 0, 0],
          em: 0,
          et: 0,
          act: 0,
          wind: 0,
          score: 0,
        };
        entry = { p, ws, done, echo: 0, time: now, next: 0, pending: [] };
        clearTimeout(timer);
        if (r.players.size >= r.cap) {
          r.waiting.push(entry);
          this.positions(r);
        } else r.players.set(p.id, entry);
        return;
      }
      const p = entry.p;
      if (!r.players.has(p.id)) {
        if (m.t === "move" || m.t === "wait") entry.time = now;
        return;
      }
      if (m.t === "seat") {
        if (!m.on) {
          if (p.seat === 0) r.boat[3] = 0;
          p.seat = -1;
        } else if (p.seat < 0) {
          const used = Array.from(r.players.values(), (e) => e.p.seat);
          p.seat = [0, 1, 2, 3].find((i) => !used.includes(i)) ?? -1;
          if (p.seat < 0) send(ws, { t: "busy" });
        }
        entry.time = now;
        return;
      }
      if (m.t === "fire" && !r.legacy) {
        if (
          ![1, 2].includes(m.k) ||
          !valid(m.o, 3) ||
          !valid(m.v, 3) ||
          now < entry.next ||
          Math.hypot(...m.v) > 32
        )
          return;
        const base = p.seat >= 0 ? [r.boat[0], 1.4, r.boat[1]] : p.body;
        if (Math.hypot(...m.o.map((n, j) => n - base[j])) > 5.5) return;
        entry.next = now + 365;
        const hit = target(m.o, m.v, m.k);
        if (hit)
          entry.pending.push({ at: now + hit.t * 1000, points: hit.points });
        const event = { t: "fire", id: p.id, k: m.k, o: m.o, v: m.v };
        for (const e of r.players.values()) if (e !== entry) send(e.ws, event);
        return;
      }
      if (m.t !== "move" || !valid(m.body, 9)) return;
      const [x, y, z, yaw, pitch, step, stride, duck, swim] = m.body;
      p.body = [
        clamp(x, -810, 810),
        clamp(y, -60, 124),
        clamp(z, -810, 810),
        yaw % 6.283185,
        clamp(pitch, -1.5, 1.5),
        step % 6.283185,
        clamp(stride, 0, 1),
        clamp(duck, 0, 1),
        swim ? 1 : 0,
      ].map(round);
      p.ping = Math.round(clamp(m.ping, 0, 9999));
      p.a = Math.trunc(clamp(m.a, 0, 11));
      p.em = Math.trunc(clamp(m.em, 0, 6));
      p.et = round(clamp(m.et, 0, 12));
      p.act = Math.trunc(clamp(m.act, 0, 2));
      p.wind = round(clamp(m.wind, -1, 1));
      entry.echo = Math.round(clamp(m.n, 0, 1e12));
      entry.time = now;
      if (p.seat === 0 && valid(m.boat, 4)) {
        const [x, z, yaw, v] = m.boat;
        if (Math.hypot(x - r.boat[0], z - r.boat[1]) < 8)
          r.boat = [
            clamp(x, -780, 780),
            clamp(z, -780, 780),
            yaw % 6.283185,
            clamp(v, -5, 19),
          ];
      }
    });
    return new Response(null, { status: 101, webSocket: client });
  }
}
