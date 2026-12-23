
uniform vec4 deck,carriageway,deckPlane;
bool belowRoad(float along,float lateral,float y){
  if(deck.w==0.||y>deckPlane.x+along*deckPlane.y)return false;
  return (along>=deck.x&&along<=deck.y&&abs(lateral-deck.z-along*deckPlane.z)<deck.w)
    ||(along>=carriageway.x&&along<=carriageway.y&&abs(lateral-carriageway.z-along*deckPlane.w)<carriageway.w);
}
uniform vec2 precipitation; uniform vec4 coverTrack; uniform vec3 coverRoof;
