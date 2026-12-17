in vec2 uv;
flat in int id;
void main(){if(id==64&&length(uv-.5)>.421)discard;if((id==7||id==11)&&texture(base,vec3(uv,id)).a<.38)discard;}
