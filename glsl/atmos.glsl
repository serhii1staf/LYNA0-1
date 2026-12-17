in vec2 uv;
out vec4 frag;
// Cache scattered radiance plus transmittance, independent of the HDR panoramas.
float puff(vec3 p){
 vec3 w=textureLod(clouds,p*.4,0.).rrr-.5;
 p+=w*.011;
 return .54*textureLod(clouds,p,0.).r+.267*textureLod(clouds,p*2.07,0.).r+.13*textureLod(clouds,p*4.26,0.).r+.063*textureLod(clouds,p*8.17,0.).r;
}
void main(){
 float a=(uv.x-.5)*6.283185,b=uv.y*1.570796;
 vec3 v=vec3(sin(a)*cos(b),sin(b),-cos(a)*cos(b));
 vec3 ray=v/sqrt(v.y*v.y+.008);
 float tr=1.;vec3 sum=vec3(0);
 float silver=pow(sat(dot(v,sun)),7.);
 for(int i=0;i<10;i++){
  float u=(float(i)+.5)*.1;
  vec3 p=ray*(.052+.021*u)+vec3(.193+T*.00028,.11,.76);
  float n=puff(p);float rho=smoothstep(.587,.744,n-.53*sq(u-.5));
  float alpha=1.-exp(-rho*.36);
  float lit=sat(.53+3.2*(n-puff(p+sun*.0051))+.26*u);
  vec3 skyLight=mix(vec3(.14,.183,.228),vec3(.35,.44,.55),u);
  sum+=tr*alpha*(skyLight+beam()*lit*(.53+silver*.82));
  tr*=1.-alpha;
 }
 float w=smoothstep(.035,.19,v.y)*.74;
 frag=vec4(sum*w,mix(1.,tr,w));
}
