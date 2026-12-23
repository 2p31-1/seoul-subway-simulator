import type {Fit} from './fitout.ts'

// Suin–Bundang platforms below ground, one row per station.
// docs/seoul-bundang-platforms.md lists the photographs. The railway fitted
// the same screens everywhere: pale enamel leaning out to a lit joint in the
// ceiling, yellow pads at the doors and an amber stripe over them. Most of the
// platforms from Seolleung to Migeum also have a yellow line along the doors. Walls,
// columns and floors belong to the individual stations. Sizes are estimates.
const base:Fit={
  floor:0xc6c2ba,pads:true,pad:0xf2dcee,level:1.88,wall:0xe2e1dc,panel:[1.5,.75],joint:0x6f7072,skirt:.16,roof:3.24,ceiling:0xdbdbd8,
  lining:[0xe0e3e4,true],row:true,lights:[[2.5,'cross',2.4],[-1.3,'cross',4.8]],wells:16,bench:[0x9a5a34,0x55585b],pairs:'plain',shops:true
}
const amber=0xe3a22b,slate=0x605f62
// Pale green round the stairs from Sanggal to Maetan-Gwonseon.
const mint=0xa9c79f
// White enamelled columns about 1.2 m across from Singal to Suwon.
const white={r:.6,pitch:8.4,color:0xe8e8e4,u:3.15,base:0x26272a,style:'rings' as const,bare:true}
const cornice:[number,number,number]=[2.98,.4,0xe2b422]
const sign:[number,number,number]=[1.88,.36,amber]
// Sanggal to Mangpo: the lit joint does most of the work, with a few square
// lamps behind the columns (photographs 366, 23298, 27892, 30145 and 30148).
const sparse:Fit['lights']=[[-1.2,'panel',4.8]]
const suwon:Fit={...base,wall:0xe6e5e1,dado:[1.28,slate],joint:0x77787a,columns:white,lights:[[2.5,'panel',2.6],[-1.2,'panel',5.2]]}
const suin:Fit={...base,floor:0xd0cec9,slate:0x6a6e71,upright:true,inlay:['lines',0x5e6164],wall:0xdfe0de,dado:[.52,0xa9a6a1],panel:[1.8,.8],lights:[[2.2,'panel',2.2],[3.6,'panel',2.2]]}
// Unpainted concrete between the tracks, one bay to each 3.4 m of platform.
const slab={form:'slab' as const,length:1.15,pitch:3.4,color:0xb9beb9},shaft={...slab,form:'round' as const}
export const bundang:Record<string,Fit>={
  // Seoul Forest: tall grey enamel below, shallow courses above.
  K211:{...base,wall:0xc4c9cc,panel:[1.25,.82],floor:0xbab7b0},
  K212:{...base,vents:[.36,0x7f8482],wall:0xd6dad4,panel:[1.5,.62],floor:0xc5b9ac,joint:0x9a9f9b},
  // Gangnam-gu Office: speckled granite on the walls and the wide columns, dark bars in the floor.
  K213:{...base,wall:0xb3b2b0,panel:[1.2,.6],joint:0xa2a09c,floor:0xb8b4ae,inlay:['bars',0x5a5957],crossing:[.4,0xc08d78],lights:[[2.5,'panel',4.2],[-1.3,'panel',4.2]],columns:{...white,color:0x98938a}},
  // Seonjeongneung: speckled granite, a dark slab spreading behind each board, amber and slate floor squares.
  K214:{...base,wall:0xb4b2af,panel:[1.2,.6],joint:0x86837f,flare:0x34383d,floor:0xb6ada2,inlay:['rows',0x2c2a29],crossing:[.45,0xb8876c],lights:[[2.5,'panel',3],[-1.3,'panel',6]]},
  // Seolleung: granite cut by an amber and a green line, green columns and dark
  // slabs along the floor. In July 2026 the ceiling was open for works; the
  // finished ceiling of 2025 is shown.
  K215:{...base,pads:false,median:slab,wall:0xb9b4aa,panel:[1.2,.6],joint:0x8d887f,bands:[sign,[2.1,.07,0x3f8f55]],floor:0xa99f92,inlay:['planks',0x3d3c3d],
    lights:[[2.4,'cross',2.4],[-1.3,'cross',4.8]],columns:{...white,r:.55,color:0x5c8a45,base:0x5b5e5c}},
  // Hanti: rough granite, red square columns and a floor in three tones.
  K216:{...base,pads:false,median:slab,wall:0xaca69b,panel:[1.2,.5],joint:0x716d66,bands:[sign],stems:true,pairs:'back',floor:0xc4beb4,inlay:['frames',0x4a4a4c],columns:{...white,square:true,r:.46,color:0xa02c2a,style:undefined,base:0x3d3b3c}},
  // Dogok: one island with yellow columns, an orange ring on each.
  K217:{...base,pads:false,wall:0xb9b5aa,floor:0xc8c5bc,inlay:['bands',0x57565a],plinth:0x2c2b2d,lights:[[2.2,'along',1.5]],crossing:[.3,0xd9b24a],
    columns:{...white,bare:false,r:.8,pitch:9.6,color:0xc19a3e,ring:[2.05,.2,0xc9632f],base:0x2a2a28}},
  // Guryong: grey granite cut by black uprights, an amber strip at the signs.
  K218:{...base,median:slab,wall:0xb7b4ac,panel:[.8,.9],joint:0x7f7d77,strips:[.3,8],bands:[sign],floor:0xc3beb3},
  K219:{...base,median:slab,pairs:'back',wall:0xe4e2dd,panel:[1.2,.62],bands:[sign],floor:0xc3beb4},
  K220:{...base,median:slab,pairs:'back',wall:0xe4e4df,dado:[1.68,0xcdc3a2],panel:[1.2,.62],bands:[sign],floor:0xc8c3b9},
  // Suseo: small cream tiles with blue courses, diagonal dark bars on the floor.
  K221:{...base,median:slab,tile:'square',wall:0xe6dfc8,arcs:true,bands:[cornice],floor:0xcbc6be,inlay:['chevron',0x4b4d50],lights:[[2.5,'along',1.5],[-1.4,'along',3.6]],
    columns:{r:.5,pitch:8.4,u:3.15,color:0xe6e1d2,base:0x23497a,hoops:[[.54,.8,0x3f86bb]],style:'tiled',bare:true}},
  // Bokjeong: one island with coral columns ringed by timber seats.
  K222:{...base,pads:false,wall:0xd8cfc2,floor:0xc9bdb0,inlay:['squares',0x8d857b],lights:[[2.4,'along',1.35]],
    columns:{...white,bare:false,r:.8,pitch:9.6,color:0xa84a42,seat:0x8a5a35,base:0x7d2f2b}},
  // Gachon Univ.: straw tiles crossed by white courses, three greys on the floor.
  K223:{...base,median:slab,tile:'square',wall:0xdfc089,bands:[cornice,[2.44,.3,0xecebe3],[1.18,.3,0xecebe3]],stripe:[.3,3.2,0xecebe3,[0xecebe3,0xecebe3]],floor:0xcbc7bc,inlay:['weave',0x8b8a86]},
  // Taepyeong: herringbone brick. Yatap: plain courses under an amber cornice.
  K224:{...base,pads:false,guide:true,median:slab,tile:'herringbone',wall:0x7c4436,dado:[.6,0x9d988f],floor:0xccc3b7,inlay:['staves',0x8f8c86],lights:[[2.3,'cross',1.8],[-1.2,'cross',1.8]]},
  K225:{...base,pads:false,median:slab,wall:0xe3e0db,panel:[1.5,.72],floor:0xc7bbad,lights:[[2.4,'along',1.5],[-1.2,'along',3]]},
  K226:{...base,pads:false,guide:true,median:slab,tile:'brick',wall:0x9c5f4b,arches:0x8a4c3a,bands:[cornice],floor:0xc9c6be,inlay:['checker',0x77777a],lights:[[2.4,'along',1.8],[-1.2,'along',3.6]]},
  // Imae: narrow cream stripes with brown caps on grey tile, white columns.
  K227:{...base,median:slab,pairs:'back',wall:0xb3b9c1,panel:[1.05,.8],stripe:[.36,1.05,0xe2dcca,[0x4b4844,0x8c867b]],bands:[[1.88,.36,0xdfc940]],floor:0xbcb0a5,columns:{...white,r:.46,color:0xe6e4df}},
  // Seohyeon: stepped brown tiles round the boards, one row of tiled columns and
  // two rows of tubes along a white ceiling (photographs 4755, 6020, 28704 and
  // 33977). Photograph 18822, without ceiling panels, was taken during works.
  K228:{...base,pads:false,median:slab,pairs:'back',tile:'square',steps:true,wall:0xddd5c8,bands:[cornice],floor:0xb9aa9a,inlay:['grid',0x7d7d7c],crossing:[.5,0xcf9f4e],
    lights:[[2.2,'along',2.4],[-1.5,'along',1.25]],
    columns:{...white,r:.52,color:0xe2ddd0,hoops:[[.5,.26,0xa9683c],[2.86,.24,0xbd8a4c]],style:'tiled',base:0x9a9c9b}},
  // Sunae: white tiles with two sky blue courses under an amber cornice. Clay
  // strips in rose, brown and cream cover the columns.
  K229:{...base,pads:false,guide:true,median:slab,tile:'upright',wall:0xe4e2da,bands:[cornice,[2.37,.2,0x67a5c8],[1.08,.22,0x67a5c8]],floor:0xbdb2a8,columns:{...white,r:.55,color:0xa67960,style:'clay',base:0xa9acad}},
  // Jeongja and Migeum: cream tiles, dark squares and square tiled posts at Jeongja,
  // an amber cornice with the route over the name boards.
  K230:{...base,median:slab,tile:'square',wall:0xdcd6c0,bands:[cornice,[2.27,.1,0x86a878],[1.6,.1,0x86a878]],floor:0xc3beb7,inlay:['blocks',0x47484a],crossing:[.6,0xdcae78],lights:[[2.3,'cross',1.8],[-1.2,'cross',3.6]],
    columns:{...white,square:true,r:.5,u:3.6,color:0xdcd6c0,base:0x5c5b58,style:'tiled'}},
  K231:{...base,smoke:true,pads:false,guide:true,median:slab,tile:'square',wall:0xe3dfcf,wave:true,crossing:[.3,0xc79a72],bands:[cornice],floor:0xc8c3b7,lights:[[2.4,'along',1.8],[-1.4,'along',3.6]]},
  // Ori: two islands with lilac tiled columns and lime rings. Trains use the
  // middle pair, with columns and round plates between them. The outer walls
  // have lime tiles over a sky blue foot (photographs 2063, 23412 and 25440).
  K232:{...base,median:slab,wall:0xc9cf9c,floor:0xc9bdae,lights:[[1.24,'along',1.9]],border:[1.5,2.2,0xd79a55],
    across:{wall:0xd3d8ab,foot:[1,0x6ea3cf],bands:[[1.06,.1,0x7a2340],[1.26,.1,0x7a2340],[2.98,.34,0xe2c02e]]},
    columns:{...white,bare:false,r:.6,pitch:9.6,color:0xcdb0ba,hoops:[[.62,.2,0xb5c777],[2.72,.24,0xb5c777]],base:0x9a9b9b,style:'tiled'}},
  // Bojeong: grey panels below pale ones with light joints, ochre ones only
  // round the stairs (photographs 949, 3505, 28707 and 28808).
  K234:{...base,wall:0xd9d8cf,joint:0xcdd8dc,dado:[1.05,0x82817c],coreDado:[1.4,0xa28052],panel:[1.5,.8],floor:0xb9b9af},
  // Guseong: white columns with a dark foot, plain ochre ones at the stairs
  // (photographs 20188, 28809 and 30159).
  K235:{...base,smoke:true,wall:0xa3a19c,panel:[1.2,.62],joint:0x858480,dado:[1.18,0x77767a],floor:0xb9b8b0,core:0xcbc8b6,coreDado:[1.3,0xa07c4c],columns:{...white,exit:0xc3a660,base:0x747267,ring:[.52,.76,0x8b8a84]}},
  // Singal: a plain pale floor and light joints (photographs 950, 951, 30156).
  K236:{...base,smoke:true,wall:0xd6d7cd,joint:0xcdd8dc,dado:[.95,0x8b897b],coreDado:[1.1,0x857d68],panel:[1.4,.72],floor:0xb7b7ae,lights:[[2.5,'panel',2.8],[-1.2,'panel',5.6]]},
  // Giheung: olive panels at the foot of the walls, two islands.
  K237:{...base,wall:0xd6dacf,dado:[1.08,0x8d8c45],floor:0xb5b4ab,lights:[[2.2,'cross',2.4]],columns:{...white,pitch:9.6,ring:[.62,.96,0x96978c]}},
  K238:{...base,smoke:true,median:shaft,wall:0xe3e3de,core:mint,dado:[1.28,0x8a8c8e],floor:0xb5aeab,lights:sparse,columns:white},
  K239:{...base,median:shaft,wall:0xdee2d9,core:mint,dado:[1.18,0x555d5a],floor:0xc3bcb2,lights:sparse,columns:white},
  K240:{...base,median:shaft,wall:0xdfe0d9,dado:[1.28,slate],floor:0xafb2ae,lights:sparse,columns:white},
  // Mangpo: light blue panels and columns round the stairs (photographs 4623, 6021 and 366).
  K241:{...suwon,floor:0xb7b5b2,lights:[[2.4,'panel',4.8]],core:0x9fbcc6,columns:{...white,bare:false,pitch:9.6,exit:0x86adb8}},
  K242:{...suwon,smoke:true,median:shaft,floor:0xbcb8b2,core:mint,columns:{...white,exit:0x9ac08d}},
  K243:{...suwon,median:shaft,floor:0xc3beb6},
  // Maegyo and Suwon have orange and rose panels round the stairs.
  K244:{...suwon,smoke:true,median:shaft,floor:0xb4b3af,dado:[1.28,0x6a6668],core:0xcf8a50},
  K245:{...suwon,median:shaft,wall:0xe1dcd7,core:0xd8bdb9,floor:0xc0bab2,dado:[1.28,0x6a6668],columns:{...white,pitch:9.6}},
  K246:{...suwon,smoke:true,upright:true,floor:0xc5beb4,lights:[[2.2,'panel',2.6]],bench:[0x7d4a34,0xd6d4ce],columns:{...white,pitch:9.6,color:0x737a88,other:0xe8e8e4}},
  // Omokcheon: a low mid-grey foot and a short grey course behind each board (photographs 370, 100 and 42899).
  K247:{...suwon,upright:true,floor:0xc8c1b9,dado:[.82,0x83817d],tab:[3,.2,0x8f8f90],columns:undefined},
  // The Incheon end of 2016: pale panels over a granite foot, slate slabs at the
  // doors and slate courses across the floor.
  K269:{...suin,smoke:true,guide:true,dado:[.74,0x838281],columns:{...white,base:0x8a8b8c}},
  // Sungui and Sinpo: four curved stone ribs in one bay of the wall, blue glass
  // between them at Sinpo (photographs 3036, 30119, 382 and 25260).
  K270:{...suin,ribs:[0x9a9b99,0x82868a]},
  K271:{...suin,ribs:[0x9a9b99,0x5f9cc0]},
  // Incheon: brick arches along the middle of the island.
  K272:{...suin,upright:false,arcade:true,lights:[[2.2,'panel',2.2]],columns:{...white,r:.72,pitch:12,color:0xddd6d3,base:0x5a5452}}
}
