
uniform vec4 deck,carriageway,deckPlane;
bool belowRoad(float along,float lateral,float y){
  if(deck.w==0.||y>deckPlane.x+along*deckPlane.y)return false;
  return (along>=deck.x&&along<=deck.y&&abs(lateral-deck.z-along*deckPlane.z)<deck.w)
    ||(along>=carriageway.x&&along<=carriageway.y&&abs(lateral-carriageway.z-along*deckPlane.w)<carriageway.w);
}
uniform vec2 precipitation; uniform vec4 coverTrack; uniform vec3 coverRoof;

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
