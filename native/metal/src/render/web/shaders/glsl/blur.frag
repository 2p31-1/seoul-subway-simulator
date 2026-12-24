
uniform sampler2D inputFrame;
uniform vec2 delta;
varying vec2 vUv;
void main(){
  vec3 col=texture2D(inputFrame,vUv).rgb*.19648255;
  col+=(texture2D(inputFrame,vUv+delta*1.4117647).rgb+texture2D(inputFrame,vUv-delta*1.4117647).rgb)*.296906965;
  col+=(texture2D(inputFrame,vUv+delta*3.2941176).rgb+texture2D(inputFrame,vUv-delta*3.2941176).rgb)*.09447040;
  col+=(texture2D(inputFrame,vUv+delta*5.1764706).rgb+texture2D(inputFrame,vUv-delta*5.1764706).rgb)*.01038136;
  gl_FragColor=vec4(col,1.);
}