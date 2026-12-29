
uniform sampler2D frame;
uniform sampler2D halo;
uniform sampler2D occlusionMap;
uniform vec2 px;
uniform float exposure;
uniform float daylight;
uniform float contrast;
uniform float fx;
#ifdef WIDE
uniform float peak;
// The depth of the scene as it was drawn: 1 where only the sky is.
uniform sampler2D zMap;
#endif
#ifdef MARK
// The scene before it was enlarged with those before it, for its alpha, and
// how far it was moved to take other samples.
uniform sampler2D mark;
uniform vec2 nudge;
#endif
varying vec2 vUv;
float h(vec2 p){return fract(52.982*(fract(dot(p,vec2(.06711056,.00583715)))));}
// Only average contact light, never the underlying colours. Depth in
// the green channel keeps thin poles and straps clear of the background.
float filterAO(vec2 tc){
  vec2 center=texture2D(occlusionMap,tc).rg;
  if(center.y>.92)return 1.;
  float sum=center.x*1.5,weight=1.5;
  for(int i=-2;i<=2;i++)for(int j=-2;j<=2;j++){
    int d=i*i+j*j;
    if(d==0||d>5)continue;
    vec2 sampleAO=texture2D(occlusionMap,tc+vec2(float(i),float(j))*px).rg;
    float dz=220.*(sampleAO.y-center.y);
    float w=1./((1.+.33*float(d))*(1.+dz*dz));
    sum+=sampleAO.x*w;
    weight+=w;
  }
  return sum/weight;
}
vec3 curve(vec3 x){
  // Filmic highlight roll-off with a low black toe and restrained saturation.
  x=max(x,vec3(0.));
  return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);
}
// A camera out of doors. Whites come close to the top of the range, the shade
// under roofs and trees goes deep, and colours gain with the contrast. Fitted
// to 466 daylight photographs of station fronts.
vec3 camera(vec3 x){
  return .1875*pow(max(x,vec3(1e-5))/.15,vec3(1.32));
}
void main(){
  vec2 tc=vUv;
  vec2 v=(tc-.5);
  vec3 hdr=texture2D(frame,tc).rgb;
#ifndef SHADE
  vec3 glow=texture2D(halo,tc).rgb;
#endif
  float ao=fx>.5?filterAO(tc):1.;
  // The shade between things takes away the light of the sky, not that of the sun or of a lamp.
  // What is still bright in the picture has such a light on it, or glows by itself.
  // Sunlit concrete lies near .15 to .35 out of doors (an estimate), where contrast is on. Halls keep the shade.
  vec2 lit=mix(vec2(.45,1.5),vec2(.10,.32),clamp(contrast,0.,1.));
  ao=mix(ao,1.,.75*smoothstep(lit.x,lit.y,dot(hdr,vec3(.2126,.7152,.0722))*exposure));
#ifdef SHADE
  // Only the shade, before the scene is enlarged. One endless pixel would stay in the pictures to come.
  gl_FragColor=vec4(clamp(hdr*ao,vec3(0.),vec3(1000.)),texture2D(frame,tc).a);
#else
  hdr=hdr*ao+glow*.201;
  hdr*=exposure*(1.04-mix(.76,.14,daylight)*dot(v,v));
  hdr*=vec3(1.,1.008,1.025);
#ifdef WIDE
  // What glows says so itself, in the alpha above 1. Its brightness alone does not tell: a white panel in
  // the headlight is brighter than a signal by day. The sun is told by it, and only where nothing stands
  // before the sky: its glints on a desk or a rail stay white.
  float source=max(hdr.r,max(hdr.g,hdr.b));
#ifdef MARK
  float sky=step(1.,textureLod(zMap,tc+nudge,0.).x);
  float beyond=max(clamp(texture2D(mark,tc+nudge).a-1.,0.,1.),sky*clamp(daylight,0.,1.)*smoothstep(2.,8.,source));
#else
  float sky=fx>.5?step(.92,texture2D(occlusionMap,tc).g):step(1.,textureLod(zMap,tc,0.).x);
  float beyond=max(clamp(texture2D(frame,tc).a-1.,0.,1.),sky*clamp(daylight,0.,1.)*smoothstep(2.,8.,source));
#endif
#endif
  if(contrast>0.)hdr=mix(hdr,camera(hdr),contrast);
  vec3 c=curve(hdr);
  float l=dot(c,vec3(.2126,.7152,.0722));
  c=mix(vec3(l),c,1.048);
  c+=(vec3(-.003,.001,.006)*(1.-l));
#ifdef WIDE
  c*=1.+(peak-1.)*beyond;
#endif
  gl_FragColor=vec4(max(c,vec3(.0012)),1.);
  #include <colorspace_fragment>
  gl_FragColor.rgb+=(h(tc/px)-.5)*.0095;
#endif
}