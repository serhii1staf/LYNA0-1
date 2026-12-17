// Rooms are routed to a single coordinator. Player names and coordinates never enter the URL.
import { DurableObject } from "cloudflare:workers";
export default {
  async fetch(request, env) {
    const u = new URL(request.url);
    if (u.pathname !== "/api/sea")
      return new Response("Laguna", { status: 404 });
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket")
      return Response.json({ game: "Laguna", version: 3, slots: 8 });
    if (request.headers.has("Origin"))
      return new Response("Native game clients only", { status: 403 });
    return env.LOBBY.getByName("laguna-v3").fetch(request);
  },
};
export class Archipelago extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.rooms = new Map();
    this.clients = 0;
  }
  async fetch() {
    if (this.clients >= 96) return new Response("busy", { status: 503 });
    const [client, ws] = Object.values(new WebSocketPair());
    ws.accept();
    this.clients++;
    const rooms = this.rooms;
    const clamp = (v, lo, hi) =>
      Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : 0;
    function leave(r, p) {
      if (!r || !r.players.delete(p.id)) return;
      if (p.seat === 0) r.boat[3] = 0;
      if (!r.players.size) {
        clearInterval(r.loop);
        rooms.delete(r.code);
      }
    }
    function send(ws, obj) {
      if (ws.readyState === 1 && (ws.bufferedAmount || 0) < 32768) {
        try {
          ws.send(JSON.stringify(obj));
        } catch {
          ws.close(4001, "send");
        }
      }
    }
    function makeRoom(code) {
      const r = { code, players: new Map(), boat: [9, -11, 2.36, 0], angle: 0 };
      rooms.set(code, r);
      r.loop = setInterval(() => {
        const now = Date.now();
        for (const [id, entry] of r.players) {
          if (now - entry.time > 8500) {
            entry.ws.close(4001, "idle");
            leave(r, entry.p);
          }
        }
        const players = Array.from(r.players.values(), (e) => e.p);
        for (const e of r.players.values())
          send(e.ws, {
            t: "world",
            id: e.p.id,
            echo: e.echo,
            boat: r.boat,
            players,
          });
      }, 66);
      return r;
    }

    let r = null,
      entry = null,
      count = 0,
      mark = 0;
    const timer = setTimeout(() => {
      if (!entry) ws.close(4002, "timeout");
    }, 6500);
    let closed = false;
    const done = () => {
      if (closed) return;
      closed = true;
      try {
        ws.close(1000, "done");
      } catch {}
      this.clients--;
      clearTimeout(timer);
      if (entry) leave(r, entry.p);
    };
    ws.addEventListener("close", done);
    ws.addEventListener("error", done);
    ws.addEventListener("message", ({ data }) => {
      if (closed || ws.readyState !== 1) return;
      const binary = typeof data !== "string" || data.length > 1024;
      const now = Date.now();
      if (now - mark > 1000) {
        count = 0;
        mark = now;
      }
      if (binary || ++count > 42) return ws.close(4008, "limit");
      let m;
      try {
        m = JSON.parse(data.toString());
      } catch {
        return ws.close(4007);
      }
      if (!m || typeof m !== "object") return;
      if (!entry) {
        if (
          m.t !== "join" ||
          m.v !== 3 ||
          typeof m.name !== "string" ||
          typeof m.room !== "string" ||
          !/^[A-Z0-9]{3,14}$/.test(m.room)
        )
          return ws.close(4008, "join");
        const name = m.name
          .replace(/[^\p{L}\p{N} _-]/gu, "")
          .trim()
          .slice(0, 16);
        if (!name) return ws.close(4008, "name");
        if (!rooms.has(m.room) && rooms.size >= 12) return ws.close(4013);
        r = rooms.get(m.room) || makeRoom(m.room);
        if (r.players.size >= 8) {
          send(ws, { t: "full" });
          return ws.close(4008, "full");
        }
        const p = {
          id: crypto.randomUUID().slice(0, 12),
          name,
          ping: 0,
          a: 0,
          seat: -1,
          body: [-1.83, 1.91, 2, 0, 0, 0, 0, 0, 0],
        };
        entry = { p, ws, echo: 0, time: now };
        r.players.set(p.id, entry);
        return;
      }
      const p = entry.p;
      if (m.t === "seat") {
        if (!m.on) {
          if (p.seat === 0) r.boat[3] = 0;
          p.seat = -1;
        } else if (p.seat < 0) {
          const seats = Array.from(r.players.values(), (e) => e.p.seat);
          p.seat = [0, 1, 2, 3].find((i) => !seats.includes(i)) ?? -1;
          if (p.seat === -1) send(ws, { t: "busy" });
        }
        entry.time = now;
      }
      if (
        m.t !== "move" ||
        !Array.isArray(m.body) ||
        m.body.length !== 9 ||
        !m.body.every(Number.isFinite)
      )
        return;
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
      ];
      p.ping = Math.round(clamp(m.ping, 0, 9999));
      p.a = Math.trunc(clamp(m.a, 0, 11));
      entry.echo = Math.round(clamp(m.n, 0, 1e12));
      entry.time = now;
      if (
        p.seat === 0 &&
        Array.isArray(m.boat) &&
        m.boat.length === 4 &&
        m.boat.every(Number.isFinite)
      ) {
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
