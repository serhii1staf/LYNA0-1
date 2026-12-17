in vec2 uv;
out vec4 frag;
vec3 tone(vec3 x){return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);}
float luma(vec3 c){return sqrt(max(.00001,dot(c,vec3(.245,.65,.105))));}
vec3 resolveAA(vec2 px,vec3 center){
 vec3 tl=texture(frame,uv+px*vec2(-.67,.67)).rgb,tr=texture(frame,uv+px*.67).rgb;
 vec3 bl=texture(frame,uv-px*.67).rgb,br=texture(frame,uv+px*vec2(.67,-.67)).rgb;
 float a=luma(tl),b=luma(tr),c=luma(bl),d=luma(br),e=luma(center);
 float hi=max(e,max(max(a,b),max(c,d))),lo=min(e,min(min(a,b),min(c,d)));
 vec3 avg=(tl+tr+bl+br)*.25;
 if(hi-lo<max(.041,hi*.105))return mix(center,avg,.09);
 vec2 grad=vec2(c+d-a-b,a+c-b-d);
 grad=clamp(grad/(min(abs(grad.x),abs(grad.y))+.046*(a+b+c+d)+.005),-5.,5.)*px;
 vec3 u=(texture(frame,uv+grad*.171).rgb+texture(frame,uv-grad*.171).rgb)*.5;
 vec3 v=u*.5+.25*(texture(frame,uv+grad*.5).rgb+texture(frame,uv-grad*.5).rgb);
 vec3 aa=luma(v)<lo||luma(v)>hi?u:v;
 return mix(mix(center,aa,.73),avg,.185);
}
void main(){
 vec2 px=1./res;
 float z=depthM(texture(zbuf,uv).r);
 vec3 col=texture(frame,uv).rgb;
 vec3 nearC=(texture(frame,uv+px*vec2(.72,0)).rgb+texture(frame,uv-px*vec2(.72,0)).rgb+texture(frame,uv+px*vec2(0,.72)).rgb+texture(frame,uv-px*vec2(0,.72)).rgb)*.25;
 col=quality>0.?resolveAA(px,col):mix(col,nearC,.28);
 // Symmetric curvature in integer texels. Fractional supersampling no longer
 // modulates ambient occlusion on an otherwise continuous sloping surface.
 if(z<32.&&quality>0.){
 float occ=0.;
 vec2 ofs=vec2(1.73,.49);
 vec2 at=(floor(uv*res)+.5)*px;
 float bias=.013+.003*z;
 for(int i=0;i<4;i++){
 ofs=mat2(.707,.707,-.707,.707)*ofs;
 vec2 delta=round(ofs*clamp(22./z,1.,7.))*px;
 float a=depthM(texture(zbuf,at+delta).r);
 float b=depthM(texture(zbuf,at-delta).r);
 float h=max(z-a,z-b);
 occ+=smoothstep(bias,bias+.134,2.*z-a-b)*(1.-smoothstep(.18,.85,h));
 }
 col*=1.-occ*.074*(1.-smoothstep(14.,32.,z));
 }
 vec4 clip=vp*vec4(sun,0.);
 vec2 spot=clip.xy/max(.001,clip.w)*.5+.5;
 if(clip.w>.01&&quality>0.){
 vec2 diff=spot-uv;float L=length(diff*vec2(res.x/res.y,1.));float vis=0.;
 for(int i=0;i<12;i++){
 vec2 s=uv+diff*(float(i)*.039+.014);
 vis+=smoothstep(.997,.99996,texture(zbuf,clamp(s,.001,.999)).x);}
 col+=beam()*(.012*vis*exp(-L*3.9)+min(.08,vis*.006)*exp(-L*11.));
 }
 if(submerged){
 vec4 r=invVP*vec4(uv*2.-1.,.9,1.);vec3 v=normalize(r.xyz/r.w-cam);
 vec2 a=(v.xz-sun.xz*.67)/(.99+v.y*.84);
 float shaft=texture(noiseTex,vec2(a.x*.18+.003*T,a.y*.032)).a;
 col+=vec3(.048,.147,.203)*shaft*day*sat(1.-exp(-z*.12))*max(.08,v.y+.33);
 }
 if(any(isnan(col))||any(isinf(col)))col=max(nearC,vec3(.068));
 if(!submerged&&grade.x>.5){
   float haze=1.-exp(-.014*min(z,59.));
   float sunward=max(dot(sun,normalize((invVP*vec4(uv*2.-1.,1.,1.)).xyz-cam*(invVP*vec4(uv*2.-1.,1.,1.)).w)),0.);
   col+=vec3(1.,.784,.568)*day*haze*pow(sunward,16.)*.076;
   col*=vec3(1.+grade.z*.097,1.+grade.z*.012,1.-grade.z*.088);
 }
 col=pow(tone(max(vec3(0),col)*settings.y),vec3(.4545));
 float luminance=dot(col,vec3(.2126,.7152,.0722));
 col=mix(vec3(luminance),col,grade.y);
 col+=grade.x*(col-.42)*(.084*(1.-smoothstep(.71,1.,luminance)));
 col=clamp(col,0.,1.);
 col*=1.-.21*dot(uv-.5,uv-.5);
 if(settings.w==1.){
 vec4 layer=texture(ui,vec2(uv.x,1.-uv.y));
 col=mix(col,layer.rgb,layer.a);
 }else if(settings.z>0.){
 float t=smoothstep(0.,1.,settings.z);
 float haze=t*(settings.w>1.5?0.:.48);
 if(haze>.001){
 vec3 blur=vec3(0.);vec2 d=px*vec2(4.4,1.6);
 for(int i=0;i<12;i++){
 blur+=texture(frame,uv+d*(1.+float(i%3)*.61)).rgb;d=mat2(.731,.682,-.682,.731)*d;}
 col=mix(col,pow(tone(blur*(settings.y/12.)),vec3(.4545)),haze)*(.999-haze*.56);
 }
 vec4 layer=texture(ui,vec2(uv.x+.029*(1.-t),1.-uv.y));
 col=mix(col,layer.rgb,layer.a*t);
 }
 float dither=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
 frag=vec4(col+(dither-.5)*(.995/255.),1.);
}
