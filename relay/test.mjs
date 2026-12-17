import assert from "node:assert/strict"
import {randomBytes} from "node:crypto"
const room=randomBytes(6).toString("hex").toUpperCase()
const url=process.env.LAGUNA_TEST||"wss://laguna-rooms-lyna01.odi44972.workers.dev/api/sea"
const sleep=t=>new Promise(ok=>setTimeout(ok,t))
const clients=[]
const wait=async predicate=>{for(let i=0;i<110;i++){if(predicate())return;await sleep(70)}throw Error("timeout "+clients.map(c=>[c.world?.players?.length,c.pos,c.close].join(":")).join(" "))}
function create(i,mode="",where=room){
 const c={events:[],ws:new WebSocket(i%2&&process.env.LAGUNA_ALT||url)}
 clients.push(c)
 c.send=m=>{if(c.ws.readyState===1)c.ws.send(JSON.stringify(m))}
 c.ws.onopen=()=>{
   c.send({t:"join",name:"Моряк "+i,v:mode==="old"?3:4,auto:mode==="auto",room:where})
   c.loop=setInterval(()=>c.send({t:"move",n:Date.now()%1e10,body:[-8.3,2,20,1.57,0,.2,0,0,0],a:i%12,em:c.em||0,et:.7,ping:45,boat:[c.x??9,-11,2.36,0]}),88)
 }
 c.ws.onmessage=e=>{
    let m=JSON.parse(e.data)
    if(m.t==="world"){c.world=m;c.pos=0;c.me=m.players.find(p=>p.id===m.id)}
    else if(m.t==="queue"){c.pos=m.position}
    else c.events.push(m)
 }
 c.ws.onclose=e=>{clearInterval(c.loop);c.close=e.code}
 c.ws.onerror=()=>{c.error=true}
 return c
}
try{
 const group=Array.from({length:15},(_,i)=>create(i))
 await wait(()=>group.every(c=>c.world?.players.length===15))
 console.log("15 simultaneous clients see all peers")
 const q1=create(15);await wait(()=>q1.pos===1)
 const q2=create(16);await wait(()=>q2.pos===2)
 assert.equal(q2.world,undefined)
 q1.send({t:"seat",on:true})
 // Confirm the queued request reached the relay before freeing a spot on a faster connection.
 await sleep(1100)
 assert.equal(q1.pos,1)
 group[14].ws.close()
 await wait(()=>q1.me?.seat===-1&&q2.pos===1)
 group[13].ws.close()
 await wait(()=>q2.world?.players?.length===15)
 console.log("FIFO queue: 16th and 17th joined automatically in order, waiting clients could not take seats")
 for(let n=0;n<4;n++){
   const c=group[n]
   c.send({t:"seat",on:true})
   await wait(()=>c.me.seat===n)
 }
 group[4].send({t:"seat",on:true})
 await wait(()=>group[4].events.some(m=>m.t==="busy")&&group[0].me.seat===0)
 group[0].x=12;group[1].x=7
 await wait(()=>q1.world.boat[0]===12)
 group[5].em=2
 await wait(()=>q2.world.players.some(p=>p.em===2))
 group[5].send({t:"fire",k:1,o:[-8,1.15,20],v:[21,2.4525,0]})
 await wait(()=>q1.events.some(m=>m.t==="fire"&&m.k===1)&&group[5].me.score===6)
 group[5].send({t:"fire",k:2,o:[-8,1.15,20],v:[21,2.4525,0]})
 await wait(()=>q1.events.some(m=>m.t==="fire"&&m.k===2)&&group[5].me.score===11)
 console.log("Gesture, coconut and spear events, shared hit scoring 6+5, seat limit, driver authority OK")
 group[0].ws.close();await wait(()=>q2.world.players.length===14)
 group[4].send({t:"seat",on:true});await wait(()=>group[4].me.seat===0)
 console.log("Driver replacement OK")
 const a=create(30,"auto"),b=create(32,"auto")
 await wait(()=>a.world&&b.world&&b.world.players.some(p=>p.id===a.me.id))
 assert.match(a.world.room,/^BAY0[123]$/)
 assert.notEqual(a.world.room,room)
 const old=create(34,"old")
 await wait(()=>old.world?.players.length===1)
 console.log("Public matchmaking, room code separation, v3 isolation OK")
 if(process.env.LAGUNA_TEST?.startsWith("ws://")){
   for(let i=0;i<13;i++)create(i,"auto")
   await wait(()=>a.world.players.length===15)
   const overflow=create(48,"auto");await wait(()=>overflow.world?.room==="BAY02")
   console.log("Auto overflow to second bay OK")
 }
}finally{
 for(const c of clients){clearInterval(c.loop);c.ws.close()}
 setTimeout(()=>process.exit(process.exitCode||0),700).unref()
}
