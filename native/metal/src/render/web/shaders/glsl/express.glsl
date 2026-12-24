// 고속열차의 겉. 자리는 차의 좌표(m, 앞이 -z, 레일면이 0)이고 치수는 train/express/ktx.rs와 같다.
varying vec3 vPlace;
varying vec4 vPart;
uniform float tailLamps;

float speck(vec2 p){
  vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));
  q+=dot(q,q.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
float cloud(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(speck(i),speck(i+vec2(1.,0.)),f.x),mix(speck(i+vec2(0.,1.)),speck(i+vec2(1.)),f.x),f.y);
}
// 모서리가 둥근 네모까지의 거리. 안쪽이 음수다.
float plate(vec2 p,vec2 lo,vec2 hi,float r){
  vec2 q=abs(p-(lo+hi)*.5)-(hi-lo)*.5+r;
  return length(max(q,0.))+min(max(q.x,q.y),0.)-r;
}
float inside(float d){return 1.-smoothstep(-.5,.5,d/max(fwidth(d),.0004));}
float seam(float d,float w){
  float px=max(fwidth(d),.0004);
  return clamp((w-abs(d))/px+.5,0.,1.)*min(1.,2.*w/px);
}
// 가는 살. 한 화소보다 가늘어지면 평균 밝기로 간다.
float slats(float x,float pitch,float part){
  float u=x/pitch,w=fwidth(u);
  float s=smoothstep(part-.12,part+.12,abs(fract(u)-.5)*2.);
  return mix(s,1.-part,smoothstep(.3,.8,w));
}
float knee(float a,float b,float x){return clamp((x-a)/(b-a),0.,1.);}

// 동력차: 코끝에서 뒤로 잰 거리 d, 높이 y, 옆 x.
float windscreen(vec3 p,float d){
  float x=abs(p.x);
  float edge=1.075-.30*(p.y-2.70);
  float q=max(max(.035-x,x-edge),max(2.70-.05*x-p.y,p.y-3.44+.10*x*x));
  return max(q,d-4.75);
}
float quarter(vec3 p,float d){
  float x=abs(p.x);
  float front=1.135-.30*(p.y-2.70);
  return max(max(front-x,d-4.22),max(2.74-p.y,p.y-3.22));
}
float cabWindow(vec3 p,float d){
  float q=plate(vec2(d,p.y),vec2(4.44,2.76),vec2(5.32,3.26),.05);
  return max(max(q,(4.44+(p.y-2.76)*.45)-d),.6-abs(p.x));
}
float lampEye(vec3 p,float d){
  vec2 q=vec2(abs(p.x)-.775,p.y-1.745);
  q=vec2(q.x*.940+q.y*.342,q.y*.940-q.x*.342);
  // 안쪽 끝이 뾰족하고 아래 가장자리가 곧다.
  float r=length(vec2(q.x/.42,(q.y-.10*q.x)/max(.05,.132+.15*q.x)))-1.;
  return max(r*.14,d-2.9);
}
float powerGlass(vec3 p,float d){
  return min(min(windscreen(p,d),quarter(p,d)),min(cabWindow(p,d),lampEye(p,d)));
}

// 객차: 창. style 0은 중간차, 1은 끝 객차, 2는 특실이다.
vec2 bays(float style){return style==1.?vec2(-4.18,1.575):vec2(-4.83,1.468);}
float trailerGlass(vec3 p,float style){
  float stop=style==1.?10.57:9.07;
  vec2 b=bays(style);
  float i=clamp(floor((p.z-b.x+.18)/b.y),0.,7.);
  float a=b.x+i*b.y;
  float wide=plate(p.zy,vec2(a,1.785),vec2(a+1.09,2.495),.075);
  float small=plate(p.zy,vec2(stop-1.96,1.785),vec2(stop-1.29,2.495),.075);
  return min(wide,small);
}
float doorMiddle(float style){return style==1.?-5.95:-6.6;}
float doorGlass(vec3 p,float style){
  float m=doorMiddle(style);
  return plate(p.zy,vec2(m-.06,1.79),vec2(m+.34,2.50),.10);
}
