import type {Fit} from './fitout.ts'

// Gyeonggang Line platforms below ground, opened together in 2016. All four
// have large off-white panels on a black skirt and a blue stripe over the
// doors. docs/seoul-gyeonggang-platforms.md lists the photographs. Sizes are
// estimates from the doors and the name boards.
const base:Fit={
  floor:0xc4c1bb,pads:true,pad:0xe9cdf0,wall:0xe3e0d9,panel:[1.5,.74],joint:0x55565a,skirt:.14,roof:3.24,ceiling:0xdcdcd9,shell:0xaba9a3,
  lining:[0xe3e6e7,true],row:true,lights:[[2.4,'panel',3],[-1.3,'panel',6]],wells:16,bench:[0x9a6a3e,0x4f5255],pairs:'plain',shops:true
}
const white={r:.62,pitch:9.6,color:0xe6e4de,base:0x9d9c98,style:'rings' as const,bare:true}
export const gyeonggang:Record<string,Fit>={
  // Pangyo: a grey stone course above and below the panels, and long walls
  // with narrow openings between the roads (cab video, 15 and 24 s). The guide
  // line runs along the doors (photographs 6030 and 19684).
  K409:{...base,pads:false,wall:0xe2ded5,bands:[[2.98,.5,0x9c9a95]],dado:[.42,0x98958f],columns:{...white,color:0xdedbd4},
    median:{form:'slab',length:8.2,pitch:9.6,color:0xa8a49b}},
  // Seongnam: grey stone discs around broad columns, crossing lamps
  // (photographs 6902, 6904 and 6906).
  K410:{...base,floor:0xd2d0ca,wall:0xe4dfd4,lights:[[2.4,'cross',2.4],[-1.3,'cross',4.8]],columns:{...white,r:.72,base:0x7f807f,disc:0x77787a}},
  // Imae: grey uprights between the bays, granite floor, a guide line along it.
  // Long concrete walls stand between the roads, with narrow openings.
  K411:{...base,pads:false,wall:0xe2dfd8,strips:[.3,6,0x9a9ba4],floor:0xbdb7af,
    median:{form:'slab',length:7.2,pitch:9,color:0xa8a294}},
  // Chowol: dark green mosaic at the stairs, a grey course along the foot, and
  // walls that bend into the ceiling (photograph 2147).
  K414:{...base,form:'round',pilaster:false,wall:0xe6e5e1,dado:[.62,0x9d9a98],floor:0xb4b3b0,columns:{...white,exit:0x4d6655,mosaic:true}}
}
