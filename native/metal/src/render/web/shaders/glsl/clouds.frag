
uniform vec3 horizon;
uniform float seconds,cover,textureStrength;
varying vec3 ray;
float hashSky(vec2 p){
  vec3 p3=fract(vec3(p.xyx)*.1031);
  p3+=dot(p3,p3.yzx+33.33);
  return fract((p3.x+p3.y)*p3.z);
}
float octaveSky(vec2 p){
  vec2 a=floor(p),s=fract(p);
  s=s*s*(3.-2.*s);
  return mix(mix(hashSky(a),hashSky(a+vec2(1,0)),s.x),
    mix(hashSky(a+vec2(0,1)),hashSky(a+1.),s.x),s.y);
}
void main(){
  vec3 d=normalize(ray);
  vec2 p=d.xz*2.25/max(.03,d.y+.147)+seconds*vec2(.004,.001);
  float cl=0.,w=.505;
  for(int i=0;i<5;i++){
    cl+=w*octaveSky(p);w*=.51;
    p=mat2(1.54,-1.38,1.38,1.54)*p;
  }
  float high=smoothstep(-.06,.46,d.y);
  float sunBreak=pow(max(0.,dot(d,normalize(vec3(.6375,.6157,.4632)))),7.);
  vec3 clouds=horizon*mix(vec3(1.),vec3(.64,.71,.78)+textureStrength*(cl-.41)*1.56,high);
  clouds+=horizon*sunBreak*textureStrength*max(0.,.93-cl)*2.;
  gl_FragColor=vec4(clouds,cover);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}