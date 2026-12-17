layout(location=0) in vec3 pos;
layout(location=1) in vec3 normal;
layout(location=2) in vec2 coord;
layout(location=3) in vec4 data;
layout(location=4) in mat4 model;
layout(location=8) in vec4 tint;
out vec3 P,N,C;
out vec2 uv;
flat out int id;
void main(){
 id=int(data.w+.5);uv=coord;C=data.rgb*tint.rgb;
 if(id==15&&C.r>.59&&C.g<.092&&C.b<.09&&tint.w>1.5)C=tint.w<2.5?vec3(.025,.357,.617):vec3(.965,.418,.056);
 vec3 p=pos;
 if(id==56){
  float angle=model[0].w;vec2 axle=vec2(.342,p.z>0.?1.445:-1.437);
  p.yz=axle+mat2(cos(angle),sin(angle),-sin(angle),cos(angle))*(p.yz-axle);id=16;
 }
 if(id>=50&&id<=53){
  C=(id==50||id==52)?data.rgb*tint.rgb:data.rgb;
  if(id==50)id=55;
  if(id==51){if(tint.w==0.){gl_Position=vec4(2.,2.,2.,1.);return;}id=49;}
  if(id==52||id==53){
   float stride=sin(T*5.36+model[3].x*.035);
   p.z+=sign(p.x)*stride*(max(.86-p.y,0.)*.31-step(.212,abs(p.x))*max(1.41-p.y,0.)*.29);
   p.y+=abs(stride)*.027;id=18;
  }
 }else if(data.w<50. && (tint.w==0.||tint.w==4.)){C=data.rgb;}
 if((id>=20&&id<=27)||id==36||tint.w>5.){
 float phase=T*tint.w+model[3].x*1.74;
 if(tint.w>5.)p.x+=sin(phase+p.z*6.)*(.009+.186*max(0.,p.z));
 if(id==24)p.y+=sin(phase+p.z*2.3)*.52*max(abs(p.x)-.29,0.);
 if(id==25)p.y+=sin(phase+p.z*2.2)*.34*max(0.,p.z);
 if(id==26)p.y+=abs(p.x)*sin(phase+abs(p.x)*2.5)*.46;
 if(id==36)p.x+=sin(phase+p.z*1.6)*.175*max(0.,p.z);
 if(id==27&&tint.w>1.5){p.xz*=1.+.102*sin(phase+p.y*6.);p.x+=sin(phase-p.y*9.)*max(-p.y,0.)*.175;p.y+=.038*cos(phase);}
 }
 if(tint.w<0.){float cycle=T*1.87+tint.w; p.y+=.009*sin(cycle)*smoothstep(.75,1.41,p.y);p.x+=.018*sin(.61*cycle)*smoothstep(.91,1.78,p.y);p.z+=.021*cos(cycle)*smoothstep(.225,.309,abs(p.x));}
 P=(model*vec4(p,1.)).xyz;
 N=mat3(model)*normal; N=dot(N,N)<.0000000001?vec3(0,1,0):normalize(N);
 if(id==11||id==13||id==7||id==8||id==14||id==33){
 float w=id==33?uv.y*uv.y*.114:id==11?uv.y*uv.y*.26:max(0.,p.y)*.17;
 float f=T*1.77+P.x*.46+P.z*.51;
 float breeze=.68+.28*sin(T*.61+P.z*.048);
 P+=w*breeze*vec3(sin(f)+.22*cos(2.8*f),.38*sin(f*1.8),.51*cos(f));
 if(id==11)P.y+=.047*abs(uv.x-.5)*sin(3.2*T+P.x*2.4+P.z*1.9);}
 gl_Position=vp*vec4(P,1.);
}
