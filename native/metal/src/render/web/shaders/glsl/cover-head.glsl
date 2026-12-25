
uniform vec4 deck,carriageway,deckPlane;
bool belowRoad(float along,float lateral,float y){
  if(deck.w==0.||y>deckPlane.x+along*deckPlane.y)return false;
  return (along>=deck.x&&along<=deck.y&&abs(lateral-deck.z-along*deckPlane.z)<deck.w)
    ||(along>=carriageway.x&&along<=carriageway.y&&abs(lateral-carriageway.z-along*deckPlane.w)<carriageway.w);
}
uniform vec2 precipitation; uniform vec4 coverTrack; uniform vec3 coverRoof;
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

#ifndef WET_MIRROR
#define WET_MIRROR
float mirrored=0.;
#endif
float coverSpeck(vec2 p){
  vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));
  q+=dot(q,q.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
float coverCloud(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(coverSpeck(i),coverSpeck(i+vec2(1.,0.)),f.x),mix(coverSpeck(i+vec2(0.,1.)),coverSpeck(i+vec2(1.)),f.x),f.y);
}
