
uniform sampler2D inputFrame;
uniform vec2 pixel;
varying vec2 vUv;
vec3 a(vec2 tc){
  vec3 s=min(texture2D(inputFrame,tc).rgb,vec3(12.));
  float intensity=dot(s,vec3(.26,.56,.18));
  return s*smoothstep(.81,1.74,intensity);
}
void main(){
  vec3 x=a(vUv+pixel*vec2(-1.,-1.))+a(vUv+pixel*vec2(1.,1.))+a(vUv+pixel*vec2(1.,-1.))+a(vUv+pixel*vec2(-1.,1.));
  gl_FragColor=vec4(x*.25,1.);
}