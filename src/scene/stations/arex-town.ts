import {round,type Block,type P,type Pen} from './town-parts.ts'

// Railway offices south of Geomam (A07), OSM way 95171270. A green curtain
// wall faces the tracks between white panels, with a navy parapet and a
// glazed drum at the east end (photos 42449 and 42455). Height and storeys
// are counted from the photographs. The sign on the roof is left out.
const plan:P[]=[[-27164.5,-295.9],[-27163.3,-267.7],[-27146.2,-268.4],[-27146.4,-273.9],[-27098.9,-275.9],[-27095,-281.2],[-27096.3,-292.6],[-27095,-298.9]]
const teal=0x54807f,panel=0xd5d9d9,ink=0x27343a,bar=0x2c4244
function offices(d:Pen,plan:P[]){
  d.prism(plan,-3,33,panel)
  const west:P=[-27164.5,-295.9],east:P=[-27095,-298.9],storey=3.9
  // The pane runs from east to west, so that it faces north.
  const on=(u:number):P=>[east[0]+(west[0]-east[0])*u,east[1]+(west[1]-east[1])*u]
  const face=(from:number,to:number,low:number,high:number,color:number,seed:number)=>d.pane(east,west,from,to,low,high,color,seed)
  for(let f=0;f<8;f++){
    const y=1.2+f*storey
    // Narrow lights in thin dark bars, three to a storey, the lowest opaque.
    d.wall(on(.158),on(.68),y,y+storey,bar,.06)
    for(let i=0;i<20;i++)for(const [low,high,color] of [[.06,.95,0x466d6d],[1.03,2.4,teal],[2.48,3.84,teal]])
      face(.16+i*.026,.16+(i+1)*.026-.0024,y+low,y+high,color,i*9+f)
    for(let i=0;i<3;i++)if(f)face(.74+i*.085,.74+i*.085+.06,y+1.3,y+2.7,ink,i*7+f)
    face(.02,.1,y+.5,y+storey-.5,0x4c5a5f,f)
    // Smaller openings on the car park side and both ends.
    const a:P=[-27146.4,-273.9],z:P=[-27098.9,-275.9]
    for(let i=0;i<8;i++)d.pane(a,z,(i+.2)/8,(i+.8)/8,y+1.1,y+2.7,ink,i*5+f)
    d.pane(west,[-27163.3,-267.7],.2,.8,y+1.1,y+2.7,ink,f+50)
  }
  d.wall(east,west,33,35.4,0x2b3a63,.2)
  d.prism(d.turn([[-27164.5,-295.9],[-27164.3,-292.9],[-27095.2,-295.9],[-27095,-298.9]]),32,35.4,0x2b3a63,0x8b9094)
  // Stairs in an open white frame, beside the drum.
  const drum=d.turn(round(-27101,-279,7.5,16))
  drum.forEach((p,i)=>{for(let f=0;f<8;f++)d.pane(p,drum[(i+1)%16],0,1,1.5+f*storey,4.9+f*storey,teal,i+f*17,0)})
  d.prism(drum,33,35,0xb9c0c2)
  d.prism(d.turn(round(-27101,-279,8.6,16)),35.8,37,0xc6cccd)
}
export const arexBlocks:Record<string,Block>={
  '-27129,-283':{height:33,plan,draw:offices}
}
