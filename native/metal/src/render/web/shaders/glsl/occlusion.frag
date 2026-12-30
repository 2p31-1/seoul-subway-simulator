
uniform sampler2D zMap;
uniform vec2 px;
uniform vec2 planes;
uniform float radius;
varying vec2 vUv;
float h(vec2 p){return fract(52.982*(fract(dot(p,vec2(.06711056,.00583715)))));}
float z(vec2 p){
  float v=textureLod(zMap,p,0.).x;
  return planes.x*planes.y/(planes.y-v*(planes.y-planes.x));
}
// Screen-space contact shading, with a bounded physical radius.
// Reject discontinuities rather than darkening the far tunnel behind handrails.
float cavity(vec2 p) {
  float a=z(p);
  // 그늘은 46 m에서 끝난다. 거기서 뚝 끊기면 다가오는 열차와 바닥이 그 자리에서 갑자기 어두워지므로 서서히 들인다.
  if(a>46.)return 1.;
  float window=clamp(radius/a,3.,57.);
  float result=0.;
  float rand=h(floor(p/px));
  vec2 d=vec2(cos(rand*6.283),sin(rand*6.283));
  mat2 turn=mat2(-.73736888,.67549029,-.67549029,-.73736888);
  for(int i=0;i<12;i++){
    float x=(float(i)+.68)/12.;
    float rad=1.35+window*x*x;
    vec2 delta=d*rad*px;
    float pos=a-z(p+delta);
    float neg=a-z(p-delta);
    float bias=a*.00075+.0004;
    float r=rad*a*px.y*.84;
    float lo=clamp((pos-bias)/(r+.0001),-1.,1.);
    float hi=clamp((neg-bias)/(r+.0001),-1.,1.);
    float occ=max(0.,lo+hi);
    float dist=min(pos>0.?pos:1.,neg>0.?neg:1.);
    // 한쪽이 훨씬 앞의 기둥이나 손잡이에 걸린 짝은 버린다. 가까운 쪽만 보면 뒤의 바닥에 검은 테가 한쪽으로 생긴다.
    float front=max(pos,neg)/max(a,6.);
    result+=occ*(1.-smoothstep(.085,.48,dist))*(1.-smoothstep(.08,.2,front));
    d=turn*d;
  }
  return mix(clamp(1.-result*.084,.35,1.),1.,smoothstep(20.,46.,a));
}

void main(){
  float ao=cavity(vUv);
  float depth=log2(1.+min(50.,z(vUv)))/6.;
  gl_FragColor=vec4(ao,depth,0.,1.);
}