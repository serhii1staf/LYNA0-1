layout(std140,binding=0) uniform Globals{
 mat4 vp,light,invVP,mirror;
 vec4 eyeTime,sunDay,screenPass,ship,travel,settings,grade; vec4 tracks[24],trail[24];vec4 fleet[3];
};
#define cam eyeTime.xyz
#define T eyeTime.w
#define sun sunDay.xyz
#define day sunDay.w
#define res screenPass.xy
#define pass int(screenPass.z)
#define submerged (screenPass.w>0.)
#define quality settings.x
layout(binding=0) uniform sampler2DArray base;
layout(binding=1) uniform sampler2DArray surf;
layout(binding=2) uniform sampler2D noiseTex;
layout(binding=3) uniform sampler2D skyPhoto;
layout(binding=4) uniform sampler3D clouds;
layout(binding=5) uniform sampler2DShadow shadowMap;
layout(binding=6) uniform sampler2D refl;
layout(binding=7) uniform sampler2D scene;
layout(binding=8) uniform sampler2D depth;
layout(binding=9) uniform sampler2D frame;
layout(binding=10) uniform sampler2D zbuf;
layout(binding=11) uniform sampler2D ui;
layout(binding=12) uniform sampler2D dome;
layout(binding=13) uniform sampler2D AOmap;
layout(binding=14) uniform sampler2D sunsetTex;
const float PI=3.14159265;
float sat(float a){return clamp(a,0.,1.);}
float sq(float a){return a*a;}
float depthM(float d){return .055/(1.-d*.999945);}
float noon(){return smoothstep(.035,.47,sun.y);}
float strength(){return .045+.955*day;}
vec3 beam(){return mix(vec3(1.95,.77,.285),vec3(1.48,1.357,1.132),noon())*day;}
vec3 horizon(){return mix(vec3(.028,.051,.092),mix(vec3(1.55,.721,.325),vec3(.426,.677,.951),noon()),day);}
float visibility(vec3 p,vec3 N){
 vec3 q=(light*vec4(p+N*.009,1.)).xyz*.5+.5;
 float f=max(abs(q.x-.5),abs(q.y-.5));
 if(f>.5)return 1.;
 q.z-=.000076+.00011*(1.-abs(dot(N,sun)));
 if(quality<.5)return mix(texture(shadowMap,q),1.,smoothstep(.419,.499,f));
 vec2 r=1./vec2(textureSize(shadowMap,0));
 float v=0.;
 for(int i=0;i<4;i++)v+=texture(shadowMap,q+vec3(vec2(i%2,i/2)*r*1.38-r*.69,0));
 return mix(v*.25,1.,smoothstep(.419,.499,f));
}
vec2 skyUV(vec3 v){return vec2(atan(v.x,-v.z)*.15915494+.5,asin(clamp(v.y,0.,1.))*.63661977);}
vec3 sky(vec3 v){
 vec2 uv=skyUV(v);
 float d=length(v-sun),a=atan(sun.x,-sun.z)*.159154943+.5;
 float n=noon(),h=max(0.,v.y);
 float drift=sin(T*.008)*.045;
 float phase=uv.x-a;
 float m=uv.y;
 float cap=clamp(.532/max(.03,asin(sun.y)*.63662),.69,1.92);
 float sy=m*cap/(1.+(cap-1.)*m);
 vec3 noonMap=textureLod(skyPhoto,vec2(phase+.595+drift*smoothstep(.09,.47,d),1.-sy),.34).rgb;
 vec3 evening=textureLod(sunsetTex,vec2(phase+.6+drift*.25,1.-m),.55).rgb;
 vec3 zen=mix(vec3(.12,.242,.381),vec3(.021,.125,.365),n);
 vec3 clear=mix(horizon(),zen,pow(h,.51));
 vec3 hdr=noonMap*vec3(.316,.445,.524);
 vec3 dusk=evening*vec3(.61,.381,.215);
 vec3 baseC=mix(clear,mix(dusk,hdr,n),.76*smoothstep(.006,.18,h));
 vec4 volume=textureLod(dome,uv,0.);
 vec3 glow=mix(vec3(1.73,.705,.215),vec3(.91,.885,.819),n);
 vec3 c=baseC*volume.a+volume.rgb;
 c+=glow*(.18*exp(-d*2.17)+.33*exp(-d*6.9)+.0031/(.0012+d*d));
 c=mix(vec3(.003,.008,.025)+vec3(.035,.06,.08)*exp(-h*6.),c,day);
 return c+beam()*(9.*exp(-d*92.)+30.*(1.-smoothstep(.009,.011,d)));
}
vec3 swell(vec2 p,vec2 k,float amp,float s){
 float a=dot(p,k)+T*s;
 return vec3(amp*sin(a),amp*k*cos(a));
}
vec3 swellField(vec2 p){
 return swell(p,vec2(.54,.223),.114,2.39)
       +swell(p,vec2(.891,-.367),.068,3.075)
       +swell(p,vec2(.338,1.14),.040,3.41)
       +swell(p,vec2(1.78,-1.34),.022,4.67)
       +swell(p,vec2(.21,-.303),.084,1.901)
       +swell(p,vec2(2.44,.727),.013,5.0);
}
float wave(vec2 p){return swellField(p).x;}
float caustic(vec3 p){
 vec2 q=(p.xz-sun.xz*p.y*.44)*.16;
 vec2 d=texture(noiseTex,q*.27+T*.009).rg-.5;
 return min(texture(noiseTex,q+d*.075+T*.026).b,texture(noiseTex,q-d*.042-T*.015).b);
}
vec3 underwater(vec3 rgb,vec3 v,float dist){
 vec3 deep=mix(vec3(.002,.055,.208),vec3(.004,.266,.53),sat(v.y*.86+.32))*strength()*exp(min(cam.y,0.)*.044);
 return mix(deep,rgb,exp(-dist*vec3(.119,.061,.045)));
}
