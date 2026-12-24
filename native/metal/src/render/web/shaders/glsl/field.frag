
uniform vec3 dropColor;
uniform float snow;
varying vec2 loc;
varying float density;
void main(){
  float a=mix((1.-abs(loc.x))*(1.-loc.y*loc.y),1.-smoothstep(.12,1.,dot(loc,loc)),snow);
  gl_FragColor=vec4(dropColor,a*density);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}