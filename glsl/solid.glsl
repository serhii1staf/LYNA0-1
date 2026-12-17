in vec3 P,N,C;
in vec2 uv;
flat in int id;
out vec4 frag;
layout(binding=15) uniform sampler2D district;
vec3 perturb(vec3 n,vec2 st,vec2 nm){
 vec3 dx=dFdx(P),dy=dFdy(P);
 vec2 a=dFdx(st),b=dFdy(st);
 vec3 v=cross(dy,n),u=cross(n,dx);
 vec3 t=v*a.x+u*b.x,k=v*a.y+u*b.y;
 return normalize(n+(nm.x*t-nm.y*k)*inversesqrt(max(1e-13,max(dot(t,t),dot(k,k)))));
}
void main(){
 if(pass==1&&P.y<-.12)discard;
 float opacity=1.;
 vec3 v=cam-P;float dist=length(v);v/=dist;
 vec3 n=normalize(N),albedo=C;
 float ao=1.,rough=.65,wet=0.,metal=0.;
 bool leaf=id==7||id==8||id==11||id==13||id==14||id==33;
 if(dot(n,v)<0.&&id!=0)n=-n;
 if(id==0){
 vec2 q=P.xz;
 float land=smoothstep(1.05,2.45,P.y+C.x*.89+C.z*.29);
 float reef=smoothstep(1.7,5.9,-P.y+C.y*2.6+C.z*.9);
 float stone=smoothstep(.14,.42,1.-n.y+max(0.,P.y-14.)*.009);
 vec2 st=q*.255;
 vec3 sand=texture(base,vec3(st,0)).rgb;
 vec3 detail=texture(base,vec3(q*.113+vec2(.25),1)).rgb;
 vec4 s=texture(surf,vec3(st,0));
 albedo=mix(sand*vec3(1.42,1.46,1.53),detail*vec3(2.05,2.,2.04),.53+.27*C.x);
 albedo*=1.+C.y*.072+C.z*.042;
 if(land+reef>.0){
 float layer=P.y>0.?4.:5.;
 vec2 u=q*.233;
 albedo=mix(albedo,texture(base,vec3(u,layer)).rgb*(P.y>0.?vec3(.56,.67,.51):vec3(.8,.97,1.1)),max(reef,land));
 s=mix(s,texture(surf,vec3(u,layer)),max(reef,land));
 }
 if(stone>0.){
 vec3 w=pow(abs(n),vec3(4.));w/=max(.0001,w.x+w.y+w.z);
 vec2 u=q*.16;vec2 a=P.xy*.178,b=P.zy*.178;
 vec3 rocks=texture(base,vec3(b,3)).rgb*w.x+texture(base,vec3(u,3)).rgb*w.y+texture(base,vec3(a,3)).rgb*w.z;
 albedo=mix(albedo,rocks*vec3(.78,.86,.89),stone);
 s=mix(s,texture(surf,vec3(b,3))*w.x+texture(surf,vec3(u,3))*w.y+texture(surf,vec3(a,3))*w.z,stone);
 }
 wet=1.-smoothstep(.23,.45,P.y+C.z*.07);
 albedo*=mix(vec3(1.),vec3(.71,.65,.59),wet*smoothstep(-.24,.04,P.y));
 rough=P.y<0. ? .76:mix(s.b,.24,wet);
 ao=s.a*texture(AOmap,(P.xz+vec2(352.,256.))/512.).r;
 n=perturb(n,st,(s.xy-.5)*mix(1.62,.77,wet));
 if(P.y<1.8&&P.y>-.18&&dist<33.){
 for(int k=0;k<24;k++){
 vec4 f=tracks[k];vec2 o=P.xz-f.xy;
 if(f.w>0.&&dot(o,o)<.043){
 vec2 a=vec2(sin(f.z),-cos(f.z));
 vec2 w=vec2(dot(o,vec2(-a.y,a.x)),dot(o,a));
 float foot=min(length((w-vec2(0.,.061))*vec2(15.,11.)),length((w+vec2(.008,.081))*vec2(18.,13.)));
 float mark=(1.-smoothstep(.78,1.12,foot))*sat(f.w*3.);
 albedo*=1.-mark*(.18+.17*step(.0,sin(w.y*177.)));
 n.xz+=w*mark*2.;
 }}}
 
 }else if(id<=11){
 vec2 st=id==2?vec2(uv.x,-uv.y*5.):uv;
 vec4 tex=texture(base,vec3(st,id));
 if((id==11||id==7)&&tex.a<.43)discard;
 if(id==6&&dist<90.) {
 vec3 w=abs(n); w=w*w*w;w/=max(.001,w.x+w.y+w.z);
 vec2 off=vec2(.213,.072);
 vec3 rock=texture(base,vec3(P.yz*.47,3)).rgb*w.x+texture(base,vec3(P.xz*.47+off,3)).rgb*w.y+texture(base,vec3(P.xy*.47,3)).rgb*w.z;
 tex.rgb=mix(rock*.87,tex.rgb,.22);
 }
 albedo*=tex.rgb;
 if(id==11){
 float reach=abs(uv.x-.5)*2.;
 float leaf=uv.y*39.-reach*3.7;
 float detail=1.-smoothstep(.15,.52,fwidth(leaf));
 float blade=sin(leaf*6.283);
 albedo*=1.+detail*(.089*blade+.044*sin(leaf*24.12)-.132*smoothstep(.73,1.,blade))+.22*exp(-reach*68.);
 n=normalize(n+vec3(.113,.083,.145)*blade*detail);
 albedo*=vec3(1.07,.92,.89)*(.97+.092*cos(leaf*2.2));rough=.51;
 }
 if(id==2){
 vec2 bark=vec2(uv.x*.218,uv.y*.39);
 float grain=texture(noiseTex,bark*vec2(2.,.23)).a;
 float fiber=texture(noiseTex,vec2(uv.x*2.1,uv.y*.46)).a;
 albedo*=.854+.291*fiber;
 n=perturb(n,st,vec2(.13*(fiber-.5),.077*(grain-.5)));
 float ring=uv.y*51.+.057*sin(uv.x*31.4)+grain*.69;
 float scar=1.-smoothstep(.024,.127,abs(fract(ring)-.5));
 float luma=dot(albedo,vec3(.29,.55,.16));
 albedo=mix(albedo,luma*vec3(1.19,.913,.699),.73);
 albedo*=.819+.36*grain-.235*scar*(1.-smoothstep(.1,.56,fwidth(ring)));rough=.81;}
 if(id!=11){
 vec4 mr=texture(surf,vec3(st,id));
 ao=mr.a;rough=mr.b;
 n=perturb(n,st,(mr.xy-.5)*1.62);
 }
 if(id==6||id==10){wet=1.-smoothstep(.04,.54,P.y);albedo*=1.-wet*.38;rough=mix(rough,.29,wet);}
 }else if(id==33){
 float w=abs(uv.x-.5),vein=uv.y*59.-w*6.1;
 if(w>.175&&fract(vein*.171)<.034&&sin(floor(vein*.171)*7.4)>.19)discard;
 albedo*=.84+.11*cos(vein*6.28)+.09*texture(noiseTex,uv*.27).a+.4*exp(-w*120.);
 n=normalize(n+.076*sin(vein*6.28)*vec3(1.,.42,.613));rough=.44;
 }else if(id==13||id==14){
 albedo*=.84+.16*abs(uv.x-.5)+.08*sin(uv.y*134.+abs(uv.x-.5)*17.)+.085*texture(noiseTex,uv*.51).a;
 }else if(id==15){rough=.215;metal=.135;}
 else if(id==16){rough=.15;metal=.9;}
 else if(id==17){rough=.36;albedo*=.912+.014*sin(uv.y*193.+uv.x*11.)+.12*texture(noiseTex,uv*vec2(2.1,1.)).a;}
 else if(id==18){albedo*=.78+.2*texture(noiseTex,P.xz*3.3).a;}
 else if(id==19){
 vec2 st=P.xz*1.1+P.y*vec2(.39,.84);
 vec3 grit=texture(base,vec3(st,5)).rgb;
 vec4 relief=texture(surf,vec3(st,5));
 n=perturb(n,st,(relief.xy-.5)*1.29);
 albedo*=.53+grit*.73+texture(noiseTex,st*1.6).a*.25;
 albedo=mix(albedo,vec3(.68,.56,.448),.14);
 rough=.79;
 }
 else if(id>=20&&id<=23){
 float sy=sin(uv.x*6.283185);
 float line=sin(uv.y*21.5+sy*1.166+sin(uv.y*13.)*.36);
 if(id==20)albedo=mix(albedo,vec3(.05,.074,.102),smoothstep(.04,.16,line));
 if(id==21)albedo=mix(albedo,vec3(.91,.94,.85),smoothstep(.64,.76,line));
 if(id==22){
 float stripe=abs(sy-.43*sin(uv.y*3.12));
 albedo=mix(albedo,vec3(.012,.052,.11),1.-smoothstep(.064,.156,stripe));
 albedo=mix(albedo,vec3(.05,.13,.235),(1.-smoothstep(.0,.07,length(vec2(uv.y-.611,sy-.11)))));
 }
 if(id==23)albedo=mix(albedo,vec3(.054,.11,.2),smoothstep(.42,.57,line));
 float stripePattern=sin(uv.x*246.+sin(uv.y*143.)*1.57)*sin(uv.y*163.);
 albedo*=.97+.077*stripePattern;
 albedo=mix(albedo,vec3(.858,.86,.814),.39*smoothstep(.27,1.,-sy));
 rough=.29;
 }else if(id==36){
 vec2 st=uv*vec2(31.,43.);
 st+=texture(noiseTex,uv*.156).ra*.89;
 vec2 a=fract(st)-.5;
 float spots=(1.-smoothstep(.122,.21,length(a)))*smoothstep(-.52,.13,sin(uv.x*6.283));
 albedo=mix(albedo,vec3(.84,.873,.87),spots*.74);rough=.34;
 }else if(id==37){
 vec2 q=uv*vec2(19.,8.);
 float ridges=sin((q.x+.72*sin(q.y*4.+q.x*1.56)+.22*sin(q.y*11.))*6.283);
 albedo*=.75+.23*ridges+.109*texture(noiseTex,uv).a;
 n=normalize(n+vec3(.156,.082,.179)*ridges);rough=.76;
 }else if(id==34||id==35){
 vec2 st=abs(n.y)>.63?P.zx:vec2(abs(n.x)>.65?P.z:P.x,P.y);
 vec2 grain=st*vec2(.039,.457);
 grain.y+=.054*texture(noiseTex,st*.034).a+.005*sin(3.5*st.x);
 if(id==35){grain=vec2(uv.x*1.93,uv.y*.019);rough=.87;}
 float f=texture(noiseTex,grain).a;
 float z=texture(noiseTex,grain*vec2(.281,3.6)).a;
 float knots=texture(noiseTex,st*vec2(.063,.132)).a;
 float fibre=.5+.5*cos(178.*grain.y+6.*f+17.*knots);
 fibre=mix(fibre,.5,smoothstep(.01,.036,fwidth(grain.y)));
 albedo*=vec3(1.07,.95,.82)*(.52+.38*f+.287*z+.146*fibre+.142*knots);
 n=normalize(n+vec3(f-.5,z+fibre*.24-.62,.0)*.21);
 }else if(id==32){
 albedo*=.77+.13*cos(uv.x*71.)+.11*sin(uv.y*12.);
 albedo*=1.-.67*smoothstep(.85,.96,uv.y);
 }else if(id==24||id==25||id==26){float f=texture(noiseTex,uv*2.).a;albedo*=.82+.28*f;}
 if(id==24){vec2 st=uv*vec2(17.,9.);st.x+=.5*mod(floor(st.y),2.);albedo*=.53+.55*smoothstep(.33,.48,length(fract(st)-.5));}
 if(id==29){
 vec2 st=uv*vec2(11.,6.);st.x+=.5*mod(floor(st.y),2.);
 vec2 point=abs(fract(st)-.5);
 float hull=smoothstep(.456,.501,max(point.x,point.y+.315*point.x));albedo*=.97+.165*sin(length(point)*27.);
 albedo=mix(albedo*(.86+texture(noiseTex,uv*.822).a*.51),vec3(.69,.531,.285),hull);}
 if(id==27)albedo*=1.13;
 if(id==39){
 // Fibres follow the husk UVs, so the detail stays attached during the throw.
 vec2 st=uv*vec2(2.,.125);
 vec4 fibres=texture(noiseTex,st);
 float grain=texture(noiseTex,uv*vec2(5.,.345)+.08*fibres.ba).r;
 albedo*=vec3(.92,1.,1.09)*(.68+.51*fibres.g+.55*grain);
 n=perturb(n,uv,vec2((grain-.5)*.37,(fibres.b-.5)*.13));
 rough=.79;
 }
 if(id==43){
    vec2 flower=vec2(fract(uv.x*7.)-.5,(uv.y-.57-.074*cos(uv.x*18.8496))*.814);
    float l=length(flower)-.188-.058*cos(4.*atan(flower.y,flower.x)+uv.x*6.28318);
    albedo=mix(vec3(.648,.367,.857),albedo,smoothstep(-.009,.009,l));
    albedo*=.966+.073*texture(noiseTex,uv*vec2(12.,1.)).a;
 }
 if(id==42){
 vec4 sponge=texture(noiseTex,uv*1.93);
 float cells=smoothstep(.53,.79,sponge.a);
 albedo*=1.025-.165*cells;
 n=perturb(n,uv,.162*(sponge.xy-.5));
 }
 if(id==40){rough=.38;albedo*=mix(vec3(.73,.82,.95),vec3(1.),smoothstep(-.85,.45,n.y));}
 vec3 emissive=vec3(0.);
 float pane=0.;
 if(id==44||id==45||id==54){
  vec2 p=P.xz-vec2(488.,-168.);
  float r=id==54?3.:abs(uv.y-.5)*12.,t=14.;
  float grain=texture(noiseTex,p*.169).r-.5;
  float stains=texture(noiseTex,p*.012).g-.5;
  float gloss=smoothstep(.11,.35,stains+grain*.16);
  if(id==44||id==54){
   float sand=texture(noiseTex,p*2.7).r-.5;
   albedo=vec3(.249,.248,.265)*(1.+grain*.17+stains*.11+sand*.4-.26*gloss);
   float aa=clamp(fwidth(r),.02,.43);
   float amber=(1.-smoothstep(.054,.055+aa,abs(r-.127)))*smoothstep(7.,8.,t);
   float painted=(1.-smoothstep(.052,.06+aa,abs(r-5.91)))*smoothstep(7.,7.5,t);
   painted+=smoothstep(6.6,6.7,t)*(1.-smoothstep(8.11,8.22,t))*(1.-smoothstep(.19,.235+aa,abs(fract(r*1.21)-.5)))*(1.-smoothstep(5.41,5.8,r));
   albedo=mix(albedo,vec3(.96,.68,.19),amber*.89);
   albedo=mix(albedo,vec3(.87,.857,.8),sat(painted)*(.85+grain*.2));
   albedo*=.82+.18*smoothstep(.18,1.19,abs(r-3.));
   wet=.46+.51*gloss; rough=.48-.26*gloss;
   if(grade.x>.5&&gloss>.24){
    vec3 R=reflect(-v,n);
    emissive+=sky(R)*gloss*pow(1.-sat(n.y*v.y),3.)*.16;
   }
   n=normalize(n+vec3(grain,0.,stains)*.12);
  }else{
   vec2 blocks=p*vec2(1.69,2.39);
   blocks.x+=floor(blocks.y)*.5;
   vec2 crack=abs(fract(blocks)-.5);
   float variation=texture(noiseTex,floor(blocks)*.041).g;
   albedo=vec3(.742,.584,.499)*(.886+grain*.112+stains*.115+.205*variation-.26*smoothstep(.441,.495,max(crack.x,crack.y))*(1.-smoothstep(7.,35.,dist)));
   wet=.08;
  }
  float lane=length(vec2(r-6.,mod(P.z+10.,20.)-10.));
  emissive+=albedo*vec3(.96,.542,.26)*(1.-day)*exp(-.36*lane);
  if(id==54){
    vec2 xy=abs(uv*2.-1.);
    float k=1.-smoothstep(.68,1.,max(xy.x,xy.y)+.125*dot(xy,xy));
    albedo*=1.-.76*k;emissive*=1.-.88*k;wet*=1.-k;
  }
 }
 if((id==46||id==47)&&abs(n.y)<.65){
  float u=abs(n.x)>.5?P.z+168.:P.x-488.;
  vec2 w=vec2(u/(id==47?1.5:2.4),(P.y-1.88)/(id==47?4.:3.));
  vec2 a=abs(fract(w)-.5);
  vec2 aa=min(fwidth(w),vec2(.18));
  vec2 trim=smoothstep(vec2(.434,.347)-aa,vec2(.464,.393)+aa,a);
  pane=(1.-trim.x)*(1.-trim.y);
  float lightOn=fract(sin(dot(floor(w),vec2(37.17,97.1))+floor(P.x*.018))*4276.9);
  float room=fract(lightOn*7.1);
  vec3 warm=mix(vec3(1.,.41,.119),vec3(.47,.77,1.),smoothstep(.46,1.,room));
  pane*=.92+.08*smoothstep(.005,.024,a.x);
  emissive+=warm*(1.-day)*pane*step(.52,lightOn)*(.047+.38*room*room)*(.63+.37*fract(w.y));
  float grime=texture(noiseTex,vec2(w.x*.43,w.y*.072)).r;
  albedo*=(.66+.34*smoothstep(.32,.49,a.y))*(.87+.16*grime);
  if(id==47){
   float stripe=smoothstep(.08,.13,fract(w.y*21.));
   emissive*=.56+.44*stripe;
   albedo*=1.+.2*stripe;
  }
  albedo=mix(albedo,vec3(.105,.222,.276)*(.75+.35*lightOn),pane);
  rough=mix(.58,.102,pane);ao*=.65+.35*smoothstep(.0,.9,P.y-2.);
 }

 if(id==64){
   vec2 b=uv*2.-1.;
   float field=texture(noiseTex,uv*.073+vec2(.241,.219)).r;
   float detail=texture(noiseTex,uv*.31+vec2(.012,.04)).g;
   if(dot(b,b)>.19+.73*field+.36*detail)discard;
   albedo*=.48+.43*field+.42*detail;
   n=normalize(n+vec3(.41*b.x,.73*detail-.39,.73*field-.38));
   ao=.43+.57*uv.y;
 }
 if(id==58||id==60||id==59||id==61||id==63){
  vec2 st=abs(n.y)>.7?P.xz:vec2(abs(n.z)>.68?P.x:P.z,P.y);
  float grit=texture(noiseTex,st*1.31).x-.5;
  float fade=1.-smoothstep(38.,102.,dist);
  albedo*=.986+grit*.11;
  if(id==59){
    vec2 tile=uv*vec2(51.,17.);
    float ridge=cos(6.28318*tile.x);
    albedo*=1.-fade*(.109+ridge*.103+.29*smoothstep(.854,.983,fract(tile.y)));
    albedo*=.87+.17*texture(noiseTex,floor(tile)*.011).b;
    n=normalize(n+vec3(.16*ridge,0.,.105*ridge)*fade);
  }
  if(id==60){
    vec2 b=st*vec2(1.45,2.94);
    b.x+=floor(b.y)*.5;
    vec2 seam=abs(fract(b)-.5);
    albedo*=.88+.18*texture(noiseTex,floor(b)*.014).g-.31*smoothstep(.43,.493,max(seam.x,seam.y))*fade;
    albedo*=.68+.32*smoothstep(-.1,1.9,P.y);
  }
  if(id==61){
    float petals=texture(noiseTex,st*.495).x;
    albedo*=.49+petals*.64;
    n=normalize(n+fade*vec3(grit,.146,petals-.51));
    leaf=true;
  }
  if(id==63)albedo*=1.-.25*fade*smoothstep(.61,.96,fract(P.y*12.));
 }
 if(id==62){
  pane=.77;rough=.145;
  float curtain=.24+.76*smoothstep(.03,.22,min(uv.x,1.-uv.x));
  albedo+=vec3(.28,.21,.145)*(1.-curtain)*(.71+.29*cos(uv.x*127.));
  ao*=.56+.44*curtain;
  albedo*=.62+.35*uv.y;
  float warm=fract(sin(dot(floor(P.xz/4.),vec2(18.3,73.11))+floor(P.y*.29))*138.37);
  vec2 room=P.xz-v.xz*1.37/max(abs(dot(n,v)),.36);
  float blind=texture(noiseTex,room*.03).r;
  emissive+=mix(vec3(.026,.045,.05),vec3(.163,.107,.058),smoothstep(.28,.72,blind))*(.42+.48*uv.y)*day;
  emissive+=vec3(1.,.536,.149)*step(.488,warm)*(.08+.21*uv.y)*(1.-day);
 }
 if(id==57){
 float lights=mod(T+step(.5,abs(n.x))*7.,14.);
 bool activeLamp=C.g>.87?lights<5.8:(C.b>.12?lights>=5.8&&lights<7.:lights>=7.);
 if(activeLamp)emissive+=C*2.71;
 else albedo*=.21;
 }
 if(id==48)emissive+=C*(2.35-day*1.89);
 if(id==49){pane=1.;rough=.125;}if(id==55){rough=.23;metal=.24;}
 float oc=pass==1?1.:visibility(P,n);
 vec2 townUV=(P.xz-vec2(488.,-168.))/384.+.5;
 if(max(abs(townUV.x-.5),abs(townUV.y-.5))<.499){
  if(id==0||id==44||id==45||id==54){
   float baseAO=texture(district,townUV).r;
   ao*=baseAO;oc*=mix(.3,1.,baseAO);
   if(id==0){
    float slope=smoothstep(.41,.79,n.y);
    float fleck=texture(noiseTex,P.xz*.09).r;
    albedo=mix(albedo,vec3(.355,.489,.156)*(.69+.74*fleck),slope*smoothstep(.65,1.46,P.y)*.97);
   }
  }
  if(pass==0&&quality>0.&&dist>23.&&P.y>-.04&&id!=64){
   float pen=0.;
   for(int j=0;j<5;j++){
    float reach=3.4+float(j)*5.34;
    float top=textureLod(district,townUV+sun.xz*reach/384.,1.+float(j)*.31).g*63.75;
    pen=max(pen,smoothstep(.15,2.35,top-P.y-sun.y*reach));
   }
   oc*=1.-.78*pen*smoothstep(23.,67.,dist);
  }
  if(id==58||id==59||id==60||id==62){
    albedo*=.93;
    ao*=.61+.39*smoothstep(.0,1.1,P.y-1.89);
  }
 }
 vec3 alb=albedo*albedo;
 float nl=dot(n,sun);
 float lit=max(.0,nl);
 if(leaf)lit=.33+.73*abs(nl);
 float hemi=n.y*.5+.5;
 vec3 amb=mix(vec3(.235,.189,.122),vec3(.36,.497,.68),hemi)*(.77+.23*oc);
 amb*=mix(vec3(.91,.73,.75),vec3(1.),noon())*strength();
 amb+=vec3(.085,.061,.034)*(1.-hemi)*day;
 if(id==18)amb+=vec3(.17,.14,.12)*day;
 if(grade.x>.5){
 float beach=(1.-smoothstep(1.,8.,P.y))*smoothstep(-1.,.5,P.y);
 amb+=vec3(.165,.114,.069)*strength()*beach*(1.-hemi)*(.45+.55*oc);
 amb+=vec3(.012,.052,.061)*beach*(1.-oc);
 if(leaf)amb+=vec3(.139,.204,.063)*max(-nl,0.)*oc*strength();
 }
 vec3 indirect=amb*mix(.22,1.,ao);
 vec3 color=alb*(indirect+beam()*lit*oc)*(id==0?mix(.45,1.,ao):1.);
 if(leaf)color+=alb*vec3(.98,1.,.54)*pow(max(0.,dot(-v,sun)),3.)*oc*day;
 vec3 h=normalize(sun+v);
 float r=max(.035,rough*rough),d=sq(r)/(PI*sq(max(.0001,1.+sq(max(0.,dot(n,h)))*(sq(r)-1.))));
 if(id==38||id==42){
 float rim=pow(1.-sat(dot(n,v)),3.);
 color=mix(color,alb*(.46+.54*lit)*(.51+.49*strength()),.24);
 float wrapLight=sat((nl+.48)/1.48);
 color+=alb*(.125*wrapLight*oc + .045*hemi)*strength();
 color*=.83+.17*sat(dot(n,v));
 color+=grade.x*rim*(alb*.12+vec3(.046,.038,.016))*strength()*oc;
 }
 float nv=sat(dot(n,v));
 vec3 F=mix(vec3(.037),alb,metal);
 vec3 spec=mix(F,vec3(1.),pow(1.-sat(dot(h,v)),5.));
 color+=min(vec3(3.),beam()*spec*d*oc*lit/(.23+3.7*nv*lit));
 if((P.y>-.035&&wet>0.)||metal>0.)color+=sky(reflect(-v,n))*(metal*.33+wet*(.012+.28*pow(1.-nv,5.)))*(.4+.6*oc);
 if(pane>.01){
  vec3 reflDir=reflect(-v,n);
  float h=atan(reflDir.z,reflDir.x);
  float silo=.066+.25*fract(sin(floor(h*10.1)*15.57)*12.3);
  vec3 skyline=sky(reflDir)*vec3(.47,.69,.86)*mix(.077,.85,smoothstep(silo-.012,silo+.012,reflDir.y));
  if(id==62 && pass==0 && quality>0. && dist<90.){
    float wall=0.;
    for(int j=0;j<4;j++){
      float s=5.+float(j)*7.3;
      float top=textureLod(district,townUV+reflDir.xz*s/384.,1.).g*63.75;
      wall=max(wall,smoothstep(-.3,1.2,top-P.y-reflDir.y*s));
    }
    vec3 brick=mix(vec3(.079,.115,.094),vec3(.42,.226,.139),texture(noiseTex,reflDir.xz*.43).a);
    skyline=mix(skyline,mix(sky(reflDir)*vec3(.38,.59,.71),brick*day,wall)*(.81+.19*oc),1.-smoothstep(39.,90.,dist));
  }
  color+=skyline*(.27+.64*pow(1.-nv,2.))*pane;
 }
 color+=emissive;
 if(P.y<0.){
 color*=vec3(.68,.87,.94)*(.61+caustic(P)*2.91*oc)*exp(P.y*vec3(.116,.051,.039));}
 if(submerged)color=underwater(color,-v,dist);
 else {float f=1.-.69*smoothstep(220.,360.,P.x);color=mix(horizon(),color,exp((-0.00166*dist-0.0000030*dist*dist)*f));}
 if(id==30)color+=alb*.24*strength();
 if(id==55){vec3 ray=reflect(-v,n);float h=atan(ray.z,ray.x);float b=.11+.36*fract(sin(floor(h*11.)*11.71)*174.2);float mask=smoothstep(b-.05,b+.05,ray.y);color+=mix(vec3(.044,.065,.084)*strength(),sky(ray),mask)*(.081+.42*pow(1.-nv,3.));} if(id==15 && !submerged){
 float edge=.068+.59*pow(1.-nv,3.);
 vec3 R=reflect(-v,n);
 vec3 finish=R.y>0.?sky(R):vec3(.08,.34,.36)*strength()*mix(.52,1.,-R.y);
 color=mix(color,finish,edge*(.41+.59*oc));
 }
 if(id==27){
 float rim=pow(1.-nv,2.);
 color=mix(color,vec3(.044,.325,.513),.29*float(submerged))+
 vec3(.148,.087,.182)*(.33+rim+pow(abs(cos(uv.x*31.416)),12.)*.44)*exp(-dist*.091);}
 if(id==28){
 vec3 R=reflect(-v,n);
 float F=pow(1.-nv,3.);
 vec3 scene=R.y>0.?sky(R):mix(horizon(),vec3(.031,.337,.384)*strength(),smoothstep(-.02,.23,-R.y));
 float specular=pow(sat(dot(sun,R)),820.)*oc;
 opacity=clamp(.146+.59*F+specular,.13,.83);
 color=mix(vec3(.054,.216,.273)*strength(),scene,.46+.52*F)+beam()*specular*3.2;
 }
 if(id==31){
 vec2 p=uv-.5;p.x*=2.64;
 float field=texture(noiseTex,p*.043+ship.xy*.00073).a+.24*p.x;
 vec3 sea=mix(vec3(.009,.152,.186),vec3(.109,.51,.52),smoothstep(.23,.72,field));
 color=mix(sea,vec3(.6,.472,.221),smoothstep(.72,.76,field));
 vec2 grid=abs(fract(p*4.)-.5);color*=1.-.26*smoothstep(.475,.487,max(grid.x,grid.y));
 if(abs(p.x)<.064-.076*p.y&&abs(p.y)<.147)color=vec3(1.,.34,.145);}
 if(any(isnan(color))||any(isinf(color)))color=alb*.5;
 frag=vec4(color,opacity);
}
