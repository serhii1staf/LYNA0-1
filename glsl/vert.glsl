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
 vec3 p=pos;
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
 P+=w*vec3(sin(f)+.32*cos(2.8*f),.43*sin(f*1.8),.45*cos(f));}
 gl_Position=vp*vec4(P,1.);
}
