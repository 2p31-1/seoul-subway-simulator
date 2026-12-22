import type {Fit} from './fitout.ts'

// GTX-A platforms. docs/seoul-gtx-platforms.md lists the photographs. The
// northern section of 2024 has one unbroken line of light over the doors,
// timber slats in front of the stairs and orange fire cabinets. The southern
// section shares pale stone panels, and Guseong is lined with ribbed steel.
const north:Fit={
  floor:0xcbc8c2,pads:true,wall:0xcfcac3,panel:[1.5,.74],joint:0x4d4b49,skirt:.1,dado:[.74,0x9b9792],roof:3.36,ceiling:0xd9d9d6,
  lining:[0xeceae7,true],row:true,lights:[[-1.2,'cross',4.8]],wells:20,timber:0x9c6236,cabinet:0xe06420,
  bench:[0x54575a,0x3d4043]
}
const south:Fit={
  floor:0xcac7c1,pads:true,wall:0xd9d3c9,panel:[1.4,.74],joint:0x5a5754,skirt:.16,roof:3.3,ceiling:0xdcdcd9,
  lining:[0xeeecea,true],lights:[[1.45,'spot',2.4],[2.6,'along',2.4]],wells:20,bench:[0x8a4a2f,0x4b4e52]
}
export const gtx:Record<string,Fit>={
  X101:north,
  X102:north,
  X103:north,
  X105:north,
  // Seoul Station: polished stone, two more rows of light over the queue.
  X106:{...north,floor:0xc4c1ba,lights:[[2.6,'cross',2.4],[-1.2,'cross',4.8]]},
  // Suseo: one island shared by both directions, broad pale columns.
  X108:{...south,lights:[[1.45,'spot',2.4],[2.7,'cross',2.4]],columns:{r:.62,pitch:9.6,color:0xdedbd4,base:0x6a6865,style:'rings',bare:true}},
  X109:south,
  // Guseong: ribbed steel walls over a black floor.
  X110:{...south,floor:0x45474a,wall:0xb9bcbe,ribbed:true,lights:[[1.45,'spot',2.4],[2.6,'cross',2.4]]},
  X111:{...south,floor:0xc3c1bb}
}
