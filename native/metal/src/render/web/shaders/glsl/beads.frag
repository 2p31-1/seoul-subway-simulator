
varying vec2 surface;
uniform vec2 dimensions;
uniform float seconds,amount;
uniform vec3 dropColor;
vec3 bead(vec2 p,float speed){
  // Measure the footprint before fract(). At a cell boundary the neighbour
  // belongs to a different drop, which would leave a bright square outline.
  vec2 pixel=fwidth(p);
  vec2 grid=floor(p);
  vec3 seed=fract(vec3(grid.xyx)*vec3(.1199,.1841,.1177));
  seed+=dot(seed,seed.yzx+13.51);
  seed=fract((seed.xxy+seed.yxx)*seed.zyx);
  vec2 local=fract(p)-.5-.54*(seed.xy-.5);
  local.y+=.13*sin(seconds*speed+seed.y*141.);
  local.x+=.021*cos(seconds*speed*2.+seed.x*100.);
  float radius=mix(.028,.131,seed.z);
  local/=radius;
  local.y*=.81;
  float edge=dot(local,local);
  float feather=clamp(max(pixel.x,pixel.y)/radius,.045,1.);
  float mask=(1.-smoothstep(1.-feather,1.+feather,edge))*smoothstep(.24,.83,seed.x);
  float light=1.-smoothstep(.01,.32+feather,length(local-vec2(-.32,.51)));
  return vec3(mask,mask*smoothstep(-.13,.9,-local.y),mask*light);
}
void main(){
  vec3 highlight=bead(surface*14.3,.74)+.69*bead(surface*31.6+3.8,1.2);
  vec2 edge=min(surface,dimensions-surface);
  float fade=smoothstep(.0,.055,min(edge.x,edge.y));
  gl_FragColor=vec4(dropColor*(.076+highlight.y*.77+highlight.z*1.53),amount*fade*min(.7,.37*highlight.x+.27*highlight.z));
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}