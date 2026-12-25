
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
// The nearest station and the next one, each from the track there.
uniform vec4 roofTrack,nextTrack,nextNear,nextFar,nextHalls; uniform vec3 nextRoof;
float roofed(vec2 delta,vec4 rails,vec3 roof,vec4 beside,vec4 beyond,vec4 halls){
  float along=dot(delta,rails.zw);
  float lateral=dot(delta,vec2(-rails.w,rails.z));
  float open=max(max(skyStrip(lateral,beside.xy),skyStrip(lateral,beside.zw)),max(skyStrip(lateral,beyond.xy),skyStrip(lateral,beyond.zw)));
  return smoothstep(roof.x-2.,roof.x,along)*(1.-smoothstep(roof.y,roof.y+2.,along))*(1.-smoothstep(roof.z-1.,roof.z+1.,abs(lateral)))*
    (1.-open*(1.-max(skyStrip(along,halls.xy),skyStrip(along,halls.zw))));
}
// The mouths of the tunnels behind and ahead with the direction out, the height
// of their crowns, and 1 for an eye in the tunnel, which sees no other ground.
// From outside, the floor ends at the other end of the tunnel.
uniform vec4 mouthBehind,mouthAhead; uniform vec3 crowns; uniform vec2 bores;
bool inTunnel(vec3 displacement){
  vec2 a=(cameraPosition.xz-mouthBehind.xy)-displacement.xz;
  vec2 b=(cameraPosition.xz-mouthAhead.xy)-displacement.xz;
  float p=dot(a,mouthBehind.zw);
  float q=dot(b,mouthAhead.zw);
  if(crowns.z>.5)return p<=0.&&q<=0.;
  float y=cameraPosition.y-displacement.y;
  return (p<0.&&p>-bores.x&&y<crowns.x&&abs(dot(a,vec2(-mouthBehind.w,mouthBehind.z)))<12.)
    ||(q<0.&&q>-bores.y&&y<crowns.y&&abs(dot(b,vec2(-mouthAhead.w,mouthAhead.z)))<12.);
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
