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
   c.send({t:"join",name:"Моряк "+(i===16?0:i),owner:i===16,v:mode==="old"?3:mode==="iv"?4:5,auto:mode==="auto",room:where})
   c.loop=setInterval(()=>c.send({t:"move",n:Date.now()%1e10,deck:c.deck,body:[-8.3,2,20,1.57,0,.2,0,0,0],a:i%12,em:c.em||0,et:.7,ping:45,boat:c.motion||[c.x??9,-11,2.36,0]}),88)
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
 const standing=clients.filter(c=>c.me && c.me.seat<0 && c.ws.readyState===1)
 assert.equal(standing.length,11)
 for (const c of standing) {c.x=4;c.deck=[0,0,.91,-2,1]}
 await wait(()=>group[0].world.players.filter(p=>p.deck && p.seat===-1).length===11)
 assert.equal(group[0].world.boat[0],9)
 standing[0].deck=[5,1,90,44,1]
 await wait(()=>group[0].world.players.filter(p=>p.deck).length===10)
 for(const c of standing)c.deck=undefined
 await wait(()=>group[0].world.players.every(p=>!p.deck))
 console.log("4 seated + 11 standing on one boat, no steering from deck, invalid pose rejected, disembark OK")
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
 for (let j=1;j<=2;j++){
   for(let pos=0;pos<4;pos++){
     const c=group[5+(j-1)*4+pos]
     c.send({t:"seat",slot:j,on:true})
     await wait(()=>c.me.slot===j&&c.me.seat===pos)
   }
 }
 const people=q2.world.players
 assert.equal(new Set(people.filter(p=>p.seat>=0).map(p=>p.slot+"."+p.seat)).size,12)
 assert.equal(people.filter(p=>p.owner).length,0)
 q2.send({t:"proof",signature:"0".repeat(128)})
 q2.send({t:"summon",target:q1.me.id})
 await sleep(650)
 assert(!q2.me.owner&&!q1.events.some(e=>e.t==="warp"))
 assert.equal(q2.me.name,group[0].me.name)
 console.log("12 distinct seats on 3 boats, unsigned and invalid owner commands denied")
 const iv=create(44,"iv");await wait(()=>iv.world?.players.length===1)
 console.log("Legacy v4 room OK")
 const racer=group[4];let start=[9,-11]
 const gates=[[32,-10],[75,-30],[121,-6],[130,49],[84,74],[41,46],[28,8]]
 for(const [j,p] of gates.entries()){
    const time=Math.floor(Math.hypot(p[0]-start[0],p[1]-start[1])/1.7)+1
    for(let n=1;n<=time;n++){
      racer.motion=[0,1].map(i=>start[i]+(p[i]-start[i])*n/time).concat([1.571,17])
      await sleep(106)
    }
    start=p
    if(j<6)await wait(()=>racer.me.gate===j+1)
 }
 await wait(()=>racer.me.best>10500&&q1.events.some(e=>e.t==="finish")&&q2.events.some(e=>e.t==="finish"))
 console.log("Race via 7 ordered gates, best time and room finish event OK")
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
