import type {Fit} from './fitout.ts'

// GTX-A platforms. docs/seoul-gtx-platforms.md lists the photographs. The
// northern section of 2024 has one unbroken line of light over the doors,
// a second one along the middle of the ceiling, timber slats between it and the
// wall in front of the stairs (photographs 415, 6284, 6287, 123, 24386) and orange fire cabinets. The southern
// section shares pale stone panels, and Guseong is lined with ribbed steel.
const north:Fit={
  floor:0xcbc8c2,pads:true,wall:0xcfcac3,panel:[1.5,.74],joint:0x4d4b49,skirt:.1,dado:[.74,0x9b9792],roof:3.36,ceiling:0xd9d9d6,
  lining:[0xeceae7,true],row:true,lights:[[-2.8,'line',0],[-1.2,'cross',4.8]],wells:20,timber:[0xb39877,16],cabinet:0xe06420,
  bench:[0x54575a,0x3d4043]
}
const south:Fit={
  floor:0xcac7c1,pads:true,wall:0xd9d3c9,panel:[1.4,.74],joint:0x5a5754,skirt:.16,roof:3.3,ceiling:0xdcdcd9,
  lining:[0xeeecea,true],lights:[[1.45,'spot',2.4],[2.6,'along',2.4]],wells:20,bench:[0x8a4a2f,0x4b4e52]
}
// Columns between the platform tracks and the passing tracks.
const median={form:'slab' as const,length:1,pitch:3.2,color:0x8f8f8b}
// Glowing green strip along the foot of the wall (photographs 2915, 9101, 9109).
const strip:Fit['bands']=[[.5,.05,0x2f8f74]]
export const gtx:Record<string,Fit>={
  X101:north,
  // Kintex: the ceiling stays white almost up to the stairs (photograph 122).
  X102:{...north,bands:strip,timber:[0xb39877,8.4]},
  X103:{...north,timber:[0x8c6147,16]},
  X105:{...north,bands:strip},
  // Seoul Station: polished stone, two more rows of light over the queue.
  X106:{...north,floor:0xc4c1ba,timber:[0xa58d70,8.4],lights:[[-2.8,'line',0],[-1.2,'cross',2.4]]},
  // Suseo: one island shared by both directions, broad pale columns.
  X108:{...south,lights:[[1.45,'spot',2.4],[2.7,'cross',2.4]],columns:{r:.62,pitch:9.6,color:0xdedbd4,base:0x6a6865,style:'rings',bare:true}},
  // Seongnam: each platform track runs in a smooth lining of its own, and the
  // passing tracks lie out of sight (cab video SkpbnbSmwIE, 618 to 645 s).
  // The wall bends into the ceiling, with taupe pilasters (photographs 2884, 24118 and 45157).
  X109:{...south,bore:0xaaa499,form:'round',pilaster:0x9c8a76,lights:[[1.45,'along',2.4],[2.6,'along',2.4],[-1.9,'along',2.4]]},
  // Guseong: ribbed steel walls with taupe uprights and a rail near the top, over a black floor
  // (photographs 2035, 2037 and 25251).
  X110:{...south,median,floor:0x45474a,wall:0xb9bcbe,ribbed:true,strips:[.36,6.4,0x8a8078],bands:[[2.72,.1,0xb7b0a4]],
    lights:[[1.45,'spot',2.4],[2.3,'cross',3.2],[3.5,'cross',3.2]]},
  // Dongtan: broad grey columns before the wall, with upright stripes in green,
  // pink or blue by section, and grey stone behind them.
  X111:{...south,median,floor:0xb7b5b0,wall:0xbdb5ac,ceiling:0xc6c5c2,row:true,
    lights:[[1.45,'spot',4.8],[2.1,'cross',4.8],[3.3,'cross',4.8],[4.5,'cross',4.8]],
    columns:{r:.92,pitch:9.6,u:4.35,color:0x9d948c,base:0x8d8b87,style:'rings',bare:true,slats:[1.95,.95,[0x9dc05a,0xc78fb0,0x8fa9c4]]}}
}
