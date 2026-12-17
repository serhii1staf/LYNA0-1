import {createServer} from "node:http"
import {WebSocketServer,WebSocket} from "ws"
// Secondary entry point for clients whose network cannot reach workers.dev directly.
const server=createServer((req,res)=>{
 res.setHeader("Cache-Control","no-store")
 res.setHeader("Content-Type","application/json")
 res.end(JSON.stringify({game:"Laguna",version:5,slots:15,boats:3}))
})
const wss=new WebSocketServer({server,maxPayload:1024,perMessageDeflate:false})
wss.on("connection",(ws,req)=>{
 if(req.headers.origin||wss.clients.size>48)return ws.close(1008)
 const up=new WebSocket("wss://laguna-rooms-lyna01.odi44972.workers.dev/api/sea",{handshakeTimeout:5500,maxPayload:32768,perMessageDeflate:false})
 const queue=[]
 const stop=()=>{if(up.readyState<2)up.close();if(ws.readyState<2)ws.close()}
 for(const s of [ws,up]){s.on("error",stop);s.on("close",stop)}
 ws.on("message",(data,binary)=>{
   if(binary)return stop()
   if(up.readyState===0&&queue.length<32)queue.push(data.toString())
   if(up.readyState===1&&up.bufferedAmount<16384)up.send(data.toString())
 })
 up.on("open",()=>{for(const msg of queue)up.send(msg);queue.length=0})
 up.on("message",data=>{if(ws.readyState===1&&ws.bufferedAmount<32768)ws.send(data.toString())})
})
export default server
