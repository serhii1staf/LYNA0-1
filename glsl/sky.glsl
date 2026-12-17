in vec2 uv;
out vec4 frag;
void main(){
 vec4 ray=invVP*vec4(uv*2.-1.,.85,1.);
 vec3 v=normalize(ray.xyz/ray.w-cam);
 vec3 c=sky(v);
 if(day<.92&&v.y>0.){
 vec2 p=skyUV(v)*vec2(3100.,775.);
 vec2 a=fract(p)-.5;float r=fract(sin(dot(floor(p),vec2(91.716,27.129)))*11579.34);
 c+=(1.-day)*smoothstep(.025,.28,v.y)*vec3(.58,.76,1.)*(smoothstep(.992,1.,r)*exp(-dot(a,a)*12.)+smoothstep(.99975,.99988,dot(v,normalize(vec3(.24,.38,-.79))))*1.7);
 }
 frag=vec4(submerged?underwater(vec3(0),v,160.):c,1.);
}
