import type {Fit} from './fitout.ts'

// Airport railway platforms below ground. docs/seoul-arex-underground.md
// lists the photographs. Gimpo Int'l Airport shares its island with Line 9
// and stays in gimpo-transfer.ts.
const steel:[number,boolean]=[0x9a9ea2,true]
export const arexUnderground:Record<string,Fit>={
  // Seoul Station: slate floor, one light over the doors, and broad
  // grey columns with fine upright grooves. Photos 24980, 26714 and 27788.
  A01:{floor:0x5c5954,wall:0x8f9496,panel:[1.2,.9],bond:true,skirt:.12,roof:3.35,ceiling:0x9d9e9d,lining:steel,row:true,pads:true,
    lights:[[2.7,'cross',3.6]],wells:14,columns:{r:1.12,pitch:8.4,color:0xbfc1bf,style:'fluted'}},
  // Gongdeok: walls of dark and light stone strips, ribbed white columns.
  A02:{floor:0x706c64,wall:0xa3a5a4,second:0x5a5d60,panel:[.62,3.4],skirt:.1,roof:3.35,ceiling:0xbdbebc,lining:steel,row:true,pads:true,
    lights:[[1.75,'along',3],[3,'along',3],[-1.2,'along',5.4]],wells:16,columns:{r:1,pitch:9.6,color:0xcfd1cf,u:3.9,style:'fluted'},cubes:true},
  // Hongik Univ.: grey stone from wall to floor, tube pairs along the track.
  // Photos 29383, 4415 and 3072.
  A03:{floor:0x68645f,wall:0x64676a,panel:[1.8,.9],bond:true,joint:0x424547,skirt:.1,roof:3.3,ceiling:0x9b9a97,lining:steel,row:true,pads:true,
    lights:[[1.9,'along',2.7],[3.5,'along',2.7],[-1.3,'along',2.7]],wells:16},
  // Digital Media City: dark slate floor, thick ribbed columns, beige-grey
  // stone and a lit cove along the columns. Photo 24642.
  A04:{machine:true,floor:0x5b5954,wall:0xa6a29a,panel:[1.8,.9],skirt:.12,roof:3.35,ceiling:0xc0c0bd,lining:steel,row:true,pads:true,
    lights:[[2.6,'cross',2.7],[3.4,'line',1]],wells:14,columns:{r:.9,pitch:9.6,color:0xc4c1b9,style:'fluted'}},
  // Magongnaru: beige panels rounded into the ceiling, charcoal hoops.
  A042:{floor:0xcfcdc8,inlay:['bands',0x6b6c6e],wall:0xd3ccc1,panel:[1.8,1.15],skirt:.14,roof:3.35,ceiling:0xcfd0d0,form:'round',lining:[0x84878c,true],row:true,
    lights:[[1.75,'spot',2.4],[2.7,'panel',4.8]],wells:16},
  // Cargo Terminal: a lit cove above a fluted band, stone seats.
  A09:{pads:true,floor:0xaca59f,inlay:['bands',0x5f6062],wall:0xc3c4c3,panel:[2.4,.78],skirt:.1,roof:3.4,ceiling:0xd2d3d2,form:'arch',lining:[0xaeb1b3,true],row:true,
    lights:[[1.75,'spot',1.8],[2.8,'spot',3.6]],wells:16,cubes:true},
  // Terminal 1: tall room, air drums cased in steel, polished pale floor.
  A10:{floor:0xb8b4aa,wall:0x8b8d8a,panel:[2.4,1.2],skirt:.1,roof:5.25,ceiling:0x9c9a94,form:'hall',lining:[0x9da1a4,true],
    lights:[[2.05,'spot',2.7]],wells:14,columns:{r:.7,pitch:12,color:0xbcbdba,style:'steel'},cubes:true},
  // Terminal 2: white tiled columns under short crosswise lights.
  A11:{pads:true,floor:0xbab7b1,wall:0xdadad6,panel:[1.8,.9],bond:true,skirt:.12,roof:3.4,ceiling:0xc9cbca,lining:[0xb4b7b9,true],
    lights:[[2,'cross',1.8],[3.3,'cross',3.6]],wells:14,columns:{r:.72,pitch:10.8,color:0xe6e6e3,style:'rings'}}
}
