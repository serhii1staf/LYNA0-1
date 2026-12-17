layout(location=0)in vec3 pos;
out vec3 P;
out vec2 slope;
void main(){
 vec2 p=pos.xz+cam.xz;
 vec3 w=swellField(p);
 float fade=1.-smoothstep(45.,205.,length(pos.xz));
 vec2 f=vec2(sin(ship.z),-cos(ship.z)),a=p-ship.xy;
 float longitudinal=dot(a,f),across=abs(dot(a,vec2(-f.y,f.x)));
 float bilge=(1.-smoothstep(.57,1.025,across))*(1.-smoothstep(2.16,3.2,abs(longitudinal+.47)));
 // A local depression inside the hull leaves the continuous surface intact.
 float crest=exp(-sq((across-1.35-.16*abs(longitudinal))/.44))*smoothstep(-4.,.4,longitudinal)*(1.-smoothstep(1.,3.,longitudinal));
 P=vec3(p.x,w.x*fade-bilge*.37+crest*.154*smoothstep(1.,12.,abs(ship.w)),p.y);
 slope=w.yz*fade;
 gl_Position=vp*vec4(P,1.);
}
