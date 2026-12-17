import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
const room = randomBytes(6).toString("hex").toUpperCase(),
  pool = [];
const url =
  process.env.LAGUNA_TEST ||
  "wss://laguna-rooms-lyna01.odi44972.workers.dev/api/sea";
const sleep = (t) => new Promise((ok) => setTimeout(ok, t));
async function join(i) {
  const c = { ws: new WebSocket(i%2===0?url:(process.env.LAGUNA_ALT||url)), events: [] };
  pool.push(c);
  const send = (m) => {
    if (c.ws.readyState === 1) c.ws.send(JSON.stringify(m));
  };
  c.send = send;
  c.ws.onopen = () => {
    send({ t: "join", name: "Игрок " + i, room, v: 3 });
    c.loop = setInterval(
      () =>
        send({
          t: "move",
          n: Date.now() % 1e10,
          body: [5 + i, 2, -1, 0, 0, 0, 0.2, 0, 0],
          a: i,
          boat: [c.pos ?? 9, -11, 2.36, 0],
          ping: 38,
        }),
      94,
    );
  };
  c.ws.onmessage = (e) => {
    let m = JSON.parse(e.data);
    if (m.t === "world") c.world = m;
    else c.events.push(m.t);
  };
  c.ws.onclose = (e) => {
    clearInterval(c.loop);
    c.close = e.code;
  };
  c.ws.onerror = (e) =>
    console.log("socket error", String(e.message).slice(0, 75));
  return c;
}
let wait = async (cond) => {
  for (let i = 0; i < 55; i++) {
    if (cond()) return;
    await sleep(80);
  }
  throw Error(
    "Timeout " +
      pool
        .map((c) => [c.world?.players.length, c.close, c.events].join(":"))
        .join(" "),
  );
};
try {
  await Promise.all(Array.from({ length: 8 }, (_, i) => join(i)));
  await wait(() => pool.every((c) => c.world?.players.length === 8));
  console.log("8/8 peers in a single room, remote presence OK");
  const last = await join(8);
  await wait(() => last.events.includes("full"));
  console.log("Ninth connection rejected");
  for (let c of pool.slice(0, 5)) {
    c.send({ t: "seat", on: true });
    await sleep(146);
  }
  await wait(() => pool[4].events.includes("busy"));
  assert.equal(pool[0].world.players.filter((p) => p.seat >= 0).length, 4);
  pool[0].pos = 13;
  pool[1].pos = 8;
  await wait(() => pool.slice(0, 8).every((c) => c.world.boat[0] === 13));
  console.log(
    "Driver and 3 passengers, fifth blocked, passenger cannot overwrite boat",
  );
  pool[0].ws.close();
  await wait(() => pool[1].world.players.length === 7);
  pool[4].send({ t: "seat", on: true });
  await wait(
    () =>
      pool[4].world.players.find((p) => p.id === pool[4].world.id).seat === 0,
  );
  console.log("Disconnect, driver seat reclaimed, OK");
  setTimeout(()=>process.exit(0),450).unref();
} finally {
  for (const c of pool) {
    clearInterval(c.loop);
    c.ws.close();
  }
}
