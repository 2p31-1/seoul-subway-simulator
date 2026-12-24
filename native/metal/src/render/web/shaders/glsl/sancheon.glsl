// KTX-산천과 SRT의 겉. 자리는 차의 좌표(m, 앞이 -z, 레일면이 0)이고 치수는 train/express/sancheon.rs와 같다.
// 갈래: 40 동력차, 41 중간 객차, 42 끝 객차, 44 문짝, 50 중간 객차의 안벽, 52 끝 객차의 안벽. SRT 도장은 20을 더한다.
varying vec3 vPlace;
varying vec4 vPart;
// 등의 회로. 겉은 전조등, 후미등, 옆의 표지등, 행선 표시기이고 속은 객실, 운전실, 운전대의 화면이다.
uniform vec4 outerLamps;
uniform vec3 innerLamps;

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
// 반시계 방향으로 도는 변에서 바깥으로 잰 거리.
float edgeOf(vec2 p,vec2 a,vec2 b){
  vec2 e=normalize(b-a),q=p-a;
  return e.y*q.x-e.x*q.y;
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
  float lo=2.300+.02*x*x,hi=3.320-.08*x*x;
  vec2 q=vec2(x-.825+.045*(p.y-2.2),abs(p.y-(lo+hi)*.5)-(hi-lo)*.5)+.05;
  return max(length(max(q,0.))+min(max(q.x,q.y),0.)-.05,d-5.2);
}
// 옆의 여는 창과 그 앞의 세모 유리
float openingPane(vec2 q){
  return max(max(edgeOf(q,vec2(4.24,2.57),vec2(4.84,2.70)),edgeOf(q,vec2(4.84,2.70),vec2(4.80,3.14))),max(edgeOf(q,vec2(4.80,3.14),vec2(4.24,3.02)),edgeOf(q,vec2(4.24,3.02),vec2(4.24,2.57))));
}
float cabWindow(vec3 p,float d){
  vec2 q=vec2(d,p.y);
  float rear=openingPane(q);
  float fore=max(max(edgeOf(q,vec2(3.80,2.49),vec2(4.13,2.55)),edgeOf(q,vec2(4.13,2.55),vec2(4.13,2.98))),max(edgeOf(q,vec2(4.13,2.98),vec2(3.62,2.76)),edgeOf(q,vec2(3.62,2.76),vec2(3.80,2.49))));
  return max(min(rear,fore),.7-abs(p.x));
}
float lampEye(vec3 p,float d){
  vec2 q=vec2(abs(p.x),p.y);
  float a=max(edgeOf(q,vec2(.385,1.400),vec2(.675,1.385)),edgeOf(q,vec2(.675,1.385),vec2(.825,1.955)));
  // 산천은 바깥 위가 뾰족하고 SRT는 위가 짧은 변으로 잘려 있다.
  vec2 top=vec2(.605,vPart.w>59.5&&vPart.w<89.5?1.925:1.80);
  float b=max(edgeOf(q,vec2(.825,1.955),top),edgeOf(q,top,vec2(.385,1.400)));
  return max(max(a,b),d-2.6);
}
float crownLamp(vec3 p,float d){
  return max((length(vec2(p.x/.165,(d-3.70)/.270))-1.)*.165,3.2-p.y);
}
float powerGlass(vec3 p,float d){
  return min(min(windscreen(p,d),cabWindow(p,d)),min(lampEye(p,d),crownLamp(p,d)));
}
// 앞의 연결기 덮개
float noseCover(vec3 p,float d){
  float r=mix(.50,.40,smoothstep(.75,.95,p.y));
  return max(plate(vec2(p.x,p.y),vec2(-.86,.34),vec2(.86,1.36),r),d-1.7);
}

// 객차. style 0은 중간차, 1은 끝 객차다.
float reach(float style){return style>.5?10.85:9.35;}
float firstBay(float style){return style>.5?-5.80:-4.30;}
float bayPane(vec3 p,float style){
  float a=firstBay(style),i=clamp(floor((p.z-a+.255)/1.78),0.,6.);
  float q=plate(p.zy,vec2(a+i*1.78,1.875),vec2(a+i*1.78+1.27,2.565),.10);
  if(style>.5)q=min(q,plate(p.zy,vec2(6.66,1.875),vec2(7.28,2.565),.10));
  return q;
}
float bandPane(vec3 p,float style){
  return plate(p.zy,vec2(firstBay(style)-.14,1.85),vec2(style>.5?7.42:7.82,2.60),.02);
}
float doorMiddle(float style){return style>.5?-7.715:-6.215;}
float doorGlass(vec3 p,float style){
  float m=doorMiddle(style);
  return plate(p.zy,vec2(m-.335,1.56),vec2(m+.335,2.60),.325);
}
