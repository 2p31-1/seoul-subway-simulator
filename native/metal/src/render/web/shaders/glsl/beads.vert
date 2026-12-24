
varying vec2 surface;
uniform vec2 dimensions;
void main(){
  surface=uv*dimensions;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}