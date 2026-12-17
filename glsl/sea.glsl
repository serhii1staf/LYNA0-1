in vec3 P;
in vec2 slope;
out vec4 frag;
void main(){
 vec3 v=cam-P;float dist=length(v);v/=dist;
 vec2 q=P.xz;
 mat2 rot=mat2(.814,.581,-.581,.814);
 vec2 a=texture(noiseTex,q*.043+vec2(.015,.006)*T).rg-.5;
 vec2 b=rot*texture(noiseTex,transpose(rot)*q*.113+vec2(.021,-.016)*T).rg-rot*vec2(.5);
 vec2 c=texture(noiseTex,q*.329+vec2(.042,.025)*T+b*.011).rg-.5;
 vec2 crossSwell=texture(noiseTex,rot*q*.019+vec2(.0072,-.0053)*T).rg-.5;
 float fade=1./(1.+dist*.031);
 vec2 geometric=mix(slope,swellField(q).yz,smoothstep(6.,23.,dist))*(1.-smoothstep(68.,270.,dist));
 vec2 d=geometric+(a*.38+b*.328+c*.234)*(.43+.57*fade)+crossSwell*.27;
 float boatDist=length(q-ship.xy);
 float ring=length(q-travel.xy);
 float disturb=travel.w*exp(-ring*1.2);
 d+=disturb*sin(21.*ring-T*9.)*.21*((q-travel.xy)/max(.001,ring));
 vec2 axis=vec2(sin(ship.z),-cos(ship.z));
 vec2 delta=q-ship.xy;
 float back=-dot(delta,axis),width=abs(dot(delta,vec2(-axis.y,axis.x)));
 float wake=smoothstep(.2,3.,back)*exp(-max(back,0.)*.136)*smoothstep(0.,6.,abs(ship.w))*(1.-smoothstep(.45,1.84,abs(width-.27*back-.68+b.y*2.)));
 if(boatDist<80.){
 for(int i=0;i<24;i++){
 vec4 u=trail[i];vec2 diff=q-u.xy;
 if(u.w>0.&&dot(diff,diff)<128.){
 float span=1.16+8.*(1.-u.w);
 float side=abs(dot(diff,vec2(cos(u.z),sin(u.z))));
 float along=dot(diff,vec2(sin(u.z),-cos(u.z)));
 float r=length(vec2(side-span+b.x*1.5,along*.59));
 wake=max(wake,u.w*(1.-smoothstep(.0,1.53,r)));
 }}}
 wake+=smoothstep(1.,8.,abs(ship.w))*smoothstep(2.5,3.75,back)*(1.-smoothstep(4.,12.,back))*(1.-smoothstep(.42,1.54,width))*.72;
 float nearest=boatDist;
 for(int j=0;j<3;j++){
    vec4 boat=fleet[j]; vec2 diff=q-boat.xy;
    if(dot(diff,diff)>625.)continue;
    nearest=min(nearest,length(diff));
    vec2 ahead=vec2(sin(boat.z),-cos(boat.z));
    float across=abs(dot(diff,vec2(-ahead.y,ahead.x)));
    float along=dot(diff,ahead);
    float vel=smoothstep(.8,13.,abs(boat.w));
    if(!submerged&&across<.82&&along> -2.97&&along<1.48&&P.y>.07)discard;
    float crest=abs(across-(1.13-.105*along+.18*b.y));
    float vTrail=abs(across-.88+.24*along+b.x);
    wake=max(wake,vel*((1.-smoothstep(.12,.63,crest))*(1.-smoothstep(1.6,3.25,abs(along)))+
       (1.-smoothstep(.03,1.17,vTrail))*smoothstep(.5,3.2,-along)*exp(min(0.,along*.127))));
 }
 d+=wake*(a+b)*.44;
 vec3 n=normalize(vec3(-d.x,1.,-d.y));
 vec2 st=gl_FragCoord.xy/res;
 float viewZ=gl_FragCoord.w;
 float thickness=max(0.,depthM(texture(depth,st).x)-1./viewZ);
 vec2 duv=n.xz*min(1.,thickness*.53)*min(.065,1.24/dist);
 vec2 coord=clamp(st+duv,.001,.999);
 float len=depthM(texture(depth,coord).r)-1./viewZ;
 if(len<.012 || (nearest<6.&&abs(len-thickness)>.65)){coord=st;len=thickness;}
 vec3 through=texture(scene,coord).rgb;
 vec3 r=reflect(-v,n);
 float nv=sat(abs(dot(n,v)));
 vec3 col;
 if(submerged){
 vec3 window=sky(normalize(vec3(-v.x,.055+max(0.,-v.y),-v.z)+n*.37));
 float tir=smoothstep(.62,.71,nv);
 col=mix(vec3(.002,.122,.32)*strength()+.09*through,mix(window,through,.44),tir);
 col+=pow(sat(dot(normalize(-v+n*.32),sun)),76.)*beam()*1.2;
 col=underwater(col,-v,dist);
 }else{
 vec4 rp=mirror*vec4(P.x,0.,P.z,1.);
 vec2 proj=rp.xy/max(.01,rp.w)*.5+.5;
 float hullProx=1.-smoothstep(2.9,7.,nearest);
 vec2 refuv=proj+(1.-.71*hullProx)*n.xz*vec2(.044,.111)*mix(.39,1.,min(1.,18./dist));
 vec3 env=sky(vec3(r.x,abs(r.y),r.z));
 if(quality>0.&&all(greaterThan(refuv,vec2(.002)))&&all(lessThan(refuv,vec2(.998)))){
 vec4 obj=texture(refl,refuv);
 env=env*(1.-obj.a)+obj.rgb;
 }
 float oc=visibility(P,vec3(0,1,0));
 float fresnel=.021+.79*pow(1.-nv,5.6)+hullProx*(.18-.08*nv);
 vec3 deep=mix(vec3(.008,.356,.319),vec3(.0015,.081,.132),1.-exp(-max(len-2.,0.)*.065));
 deep*=strength()*(.36+.64*oc)*mix(vec3(.91,.67,.5),vec3(1.),noon());
 vec3 tr=exp(-max(.0,len)*vec3(.514,.197,.138));
 col=mix(deep,through,tr);
 col=mix(col,env,fresnel);
 float glint=sat(dot(r,sun));
 float shimmer=pow(sat(dot(normalize(r+vec3(b.x*.028,0.,a.y*.037)),sun)),584.);
 col+=beam()*oc*shimmer*(.296+.186*fade);
 col+=beam()*oc*(pow(glint,312.)*1.26+pow(glint,2048.)*15.+.112*pow(glint,41.));
 vec2 coast=q+1.33*a+.5*b;
 float t=texture(noiseTex,coast*.272+vec2(.027,.018)*T).a;
 float grain=texture(noiseTex,q*1.12-b*.051+T*.009).a;
 float deltaY=thickness*max(.125,v.y);
 float lip=1.-smoothstep(.015,.375,deltaY+.068*(t-.5));
 float edge=lip*smoothstep(.006,.052,thickness);
 float surfMix=t*.62+grain*.48+crossSwell.x*.25+edge*.235+wake*.51+disturb*.46;
 float foam=smoothstep(.552,1.03,surfMix)*sat(edge*1.31+wake*1.26+disturb);
 foam+=.56*exp(-sq((deltaY-.036-.044*t)/.042))*smoothstep(.0,.058,thickness);
 vec3 foamC=vec3(.44,.555,.614)*strength()+beam()*.494*oc;
 col=mix(col,foamC,sat(foam)*(.69+.25*grain));
 col=mix(horizon(),col,exp(-dist*.00177));
 }
 if(any(isnan(col))||any(isinf(col)))col=vec3(.08,.18,.195)*strength();frag=vec4(col,1.);
}
