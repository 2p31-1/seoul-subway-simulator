

uniform vec4 deck,carriageway,deckPlane;
bool belowRoad(float along,float lateral,float y){
  if(deck.w==0.||y>deckPlane.x+along*deckPlane.y)return false;
  return (along>=deck.x&&along<=deck.y&&abs(lateral-deck.z-along*deckPlane.z)<deck.w)
    ||(along>=carriageway.x&&along<=carriageway.y&&abs(lateral-carriageway.z-along*deckPlane.w)<carriageway.w);
}

uniform vec4 skyNear,skyFar,skyHalls;
// From side to side the sky is open between the canopies of a station, except
// below the buildings over its tracks. Pairs of equal numbers are none.
float skyStrip(float at,vec2 ends){
  return step(.01,ends.y-ends.x)*smoothstep(ends.x-.3,ends.x+.3,at)*(1.-smoothstep(ends.y-.3,ends.y+.3,at));
}
float skyBetween(float along,float lateral){
  float open=max(max(skyStrip(lateral,skyNear.xy),skyStrip(lateral,skyNear.zw)),max(skyStrip(lateral,skyFar.xy),skyStrip(lateral,skyFar.zw)));
  return open*(1.-max(skyStrip(along,skyHalls.xy),skyStrip(along,skyHalls.zw)));
}

attribute vec4 seed;
uniform float seconds,snow,amount,roofY,speed;
uniform vec4 track;
uniform vec3 platform;
uniform vec2 opening,halfCoach;
uniform vec4 coaches[12];
uniform int carCount;
varying vec2 loc;
varying float density;
void main(){
  vec3 volume=vec3(72.,24.,72.);
  float clock=seconds+37.*seed.x;
  vec3 fall=mix(vec3(1.95,-13.5-6.*seed.w,.53),vec3(1.15,-1.18-1.32*seed.w,.57),snow);
  vec3 travel=fall*seconds+snow*vec3(sin(clock*1.4),.12*cos(clock),cos(clock*1.9))*.67;
  vec3 delta=mod(seed.xyz*volume+travel-cameraPosition+volume*.5,volume)-volume*.5;
  vec3 p=cameraPosition+delta;
  vec2 forward=track.zw;
  float along=dot(p.xz-track.xy,forward);
  float lateral=dot(p.xz-track.xy,vec2(-forward.y,forward.x));
  float distance=length(delta);
  density=amount*(1.-smoothstep(20.,35.,distance))*smoothstep(.37,1.65,distance);
  if(along<opening.x||along>opening.y)density=0.;
  if(belowRoad(along,lateral,p.y))density=0.;
  if(along>platform.x&&along<platform.y&&abs(lateral)<platform.z&&p.y<roofY+2.82)density*=skyBetween(along,lateral);
  vec3 trail=fall-vec3(forward.x,0.,forward.y)*speed;
  vec3 point=(viewMatrix*vec4(p,1.)).xyz;
  vec3 shift=mat3(viewMatrix)*trail*mix(.021,.007,snow)*(.58+seed.w*.61);
  vec2 segment=shift.xy-shift.z*point.xy/min(point.z,-.12);
  // What passes close to the eye makes a trail across the whole picture. It
  // must not be drawn inside the car either.
  float reach=length(segment);
  if(reach>1.5)segment*=1.5/reach;
  float close=step(distance,8.);
  vec3 tail=vec3(segment*.25,0.)*mat3(viewMatrix);
  if(p.y<roofY+.3+close*2.*abs(tail.y)){
    for(int i=0;i<12;i++){
      if(i>=carCount)break;
      vec4 car=coaches[i];
      for(int k=-2;k<3;k++){
        vec3 q=p+tail*float(k)*close;
        vec2 offset=q.xz-car.xy;
        if(q.y<roofY+.3&&abs(dot(offset,car.zw))<halfCoach.x&&abs(dot(offset,vec2(-car.w,car.z)))<halfCoach.y)density=0.;
      }
    }
  }
  if(density<=.001){gl_Position=vec4(2.,2.,2.,1.);return;}
  float size=mix(.005+.00054*distance,.011+.012*seed.w+.00063*distance,snow)*max(1.,amount);
  vec2 axis=normalize(segment+vec2(.000001));
  point.xy+=position.y*(segment*.5+axis*size)+position.x*vec2(-axis.y,axis.x)*size;
  loc=position.xy;
  density*=(.48+seed.w*.52)*mix(.44,.84,snow);
  gl_Position=projectionMatrix*vec4(point,1.);
}