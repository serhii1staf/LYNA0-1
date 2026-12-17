// One room coordinator for direct and relayed clients. Keep v3 rooms isolated for existing installs.
import { DurableObject } from "cloudflare:workers";
export default {
  async fetch(request, env) {
    if (new URL(request.url).pathname !== "/api/sea")
      return new Response("Laguna", { status: 404 });
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket")
      return Response.json({
        game: "Laguna",
        version: 5,
        slots: 15,
        boats: 3,legacy:[3,4],
      });
    if (request.headers.has("Origin"))
      return new Response("Native clients only", { status: 403 });
    return env.LOBBY.getByName("laguna-v5").fetch(request);
  },
};
const clamp = (n, lo, hi) =>
  Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : 0;
const valid = (v, n) =>
  Array.isArray(v) && v.length === n && v.every(Number.isFinite);
const round = (n) => Math.round(n * 1000) / 1000;
// Public ECDSA point only. Each connection receives a fresh nonce.
const ownerPublic="BMNmAB+nq/IDWGsnvJHlSD9xkltfAYlgbUULNJWcpkT/ySCqpgUWHlmm8XuXpUxYfmKVnFhyBjmnWpkQaD3BuHg=";
const verifyOwner=async(nonce,signature)=>{
  if(typeof signature!=="string" || !/^[0-9a-f]{128}$/.test(signature))return false;
  const key=await crypto.subtle.importKey("raw",Uint8Array.from(atob(ownerPublic),s=>s.charCodeAt(0)),{name:"ECDSA",namedCurve:"P-256"},false,["verify"]);
  return crypto.subtle.verify({name:"ECDSA",hash:"SHA-256"},key,Uint8Array.from(signature.match(/../g),v=>parseInt(v,16)),new TextEncoder().encode("Laguna/owner/v5/"+nonce));
};
const route=[[32,-10],[75,-30],[121,-6],[130,49],[84,74],[41,46],[28,8]];
function race(r,entry,now){
 const p=entry.p,b=r.fleet[p.slot];
 if(p.gate && now-entry.start>180000)p.gate=0;
 const [x,z]=route[p.gate];
 if(Math.hypot(x-b[0],z-b[1])>8)return;
 if(!p.gate)entry.start=now;
 if(++p.gate===route.length){
   const time=now-entry.start;
   p.gate=0;
   if(time<10500)return;
   p.best=Math.min(p.best||time,time);
   for(const c of r.players.values())send(c.ws,{t:"finish",name:p.name,ms:time});
 }
}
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
      fleet:[[9,-11,2.36,0],[9,-20,1.571,0],[9,-3.85,1.571,0]],
      v5:key.startsWith("5:"),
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
        boat:r.fleet[0],fleet:r.v5?r.fleet:undefined,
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
    if (r.players.delete(e.p.id) && e.p.seat === 0) r.fleet[e.p.slot][3]=0;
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
          ![3,4,5].includes(m.v) ||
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
            count: this.rooms.get(m.v+":" + code)?.players.size || 0,
            q: this.rooms.get(m.v+":" + code)?.waiting.length || 0,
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
          seat:-1,slot:0,owner:false,gate:0,best:0,
          body: [-1.83, 1.91, 2, 0, 0, 0, 0, 0, 0],
          em: 0,
          et: 0,
          act: 0,
          wind: 0,
          score: 0,
        };
        entry = { p, ws, done, echo: 0, time: now, next: 0, pending: [] };
        clearTimeout(timer);
        if(r.v5){entry.nonce=crypto.randomUUID();send(ws,{t:"challenge",nonce:entry.nonce})}
        if (r.players.size >= r.cap) {
          r.waiting.push(entry);
          this.positions(r);
        } else r.players.set(p.id, entry);
        return;
      }
      const p = entry.p;
      if(r.v5 && m.t==="proof" && entry.nonce){
        const nonce=entry.nonce;
        delete entry.nonce;
        verifyOwner(nonce,m.signature).then(ok=>{if(ok&&!closed)p.owner=true}).catch(()=>{});
        return;
      }
      if (!r.players.has(p.id)) {
        if (m.t === "move" || m.t === "wait") entry.time = now;
        return;
      }
      if(r.v5&&m.t==="summon"&&p.owner&&now>=(entry.cool||0)){
        const peer=r.players.get(m.target);
        if(!peer || peer===entry || p.seat>=0)return;
        entry.cool=now+1250;
        if(peer.p.seat===0)r.fleet[peer.p.slot][3]=0;
        peer.p.seat=-1;peer.p.gate=0;delete peer.p.deck;
        send(peer.ws,{t:"warp",o:p.body.slice(0,3)});
        send(ws,{t:"summoned"});
        return;
      }
      if (m.t === "seat") {
        if (!m.on) {
          if(p.seat===0)r.fleet[p.slot][3]=0;
          p.seat = -1;p.gate=0;
        } else if (p.seat < 0) {
          p.slot=r.v5 && Number.isInteger(m.slot) && m.slot>=0 && m.slot<3 ? m.slot:0;
          const used=Array.from(r.players.values()).filter(e=>e.p.slot===p.slot).map(e=>e.p.seat);
          p.seat = [0, 1, 2, 3].find((i) => !used.includes(i)) ?? -1;
          if (p.seat < 0) send(ws, { t: "busy" });
          else delete p.deck;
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
        const base = p.seat >= 0 ? [r.fleet[p.slot][0], 1.4, r.fleet[p.slot][1]] : p.body;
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
      // Optional local deck pose for V clients. Standing never grants helm authority.
      if (r.v5 && p.seat < 0 && !swim && valid(m.deck,5)
          && Number.isInteger(m.deck[0]) && m.deck[0]>=0 && m.deck[0]<3
          && Math.abs(m.deck[1])<=1.4 && m.deck[2]>=0 && m.deck[2]<4.3
          && m.deck[3]>=-3.8 && m.deck[3]<=3.45) {
        p.deck=m.deck.map(round);
        p.deck[4]=round(m.deck[4]%6.283185);
      } else if(p.deck) delete p.deck;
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
        if (Math.hypot(x - r.fleet[p.slot][0], z - r.fleet[p.slot][1]) < 8)
          r.fleet[p.slot]=[
            clamp(x, -780, 780),
            clamp(z, -780, 780),
            yaw % 6.283185,
            clamp(v, -5, 19),
          ];
          if(r.v5)race(r,entry,now);
      }
    });
    return new Response(null, { status: 101, webSocket: client });
  }
}
