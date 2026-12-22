import {tint,type Batch} from '../geometry.ts'
import type {Fit} from './fitout.ts'

// Gimpo Goldline platforms below ground, photographed between 2019 and 2026.
// docs/seoul-goldline.md lists the pictures behind each row.
export const goldline:Record<string,Fit>={
  // Gurae: one island, fare gates at both ends, a wavy light well.
  G101:{floor:0xcac0b4,inlay:['long',0x55585b],wall:0xe9e8e4,panel:[1.2,.9],bond:true,skirt:.13,roof:3.42,ceiling:0xdadcdd,
    form:'cove',lights:[],stairs:-1},
  // Masan: tall narrow panels with double joints and square lights.
  G102:{queue:['mat',0x3f8fcb],purifier:true,floor:0xccc3b6,pads:true,inlay:['bars',0x4b4d50],wall:0xe6e4df,panel:[.62,3.4],skirt:.15,roof:3.3,ceiling:0xd6d8d8,
    lights:[[2.5,'panel',3],[4.3,'panel',3]],stairs:-1},
  // Janggi: a lit trough and a folded paper-like wall top.
  G103:{queue:['mat',0x3f8fcb],purifier:true,floor:0xc9bfb3,pads:true,inlay:['bars',0x494b4e],wall:0xe9e7e2,panel:[1.6,3.4],skirt:.15,roof:3.3,ceiling:0xdcdedf,
    form:'fold',lights:[[2.4,'cross',1.9]],stairs:-1},
  // Unyang: a barrel vault, with dark ribbed uprights along the wall.
  G104:{queue:['mat',0x9fb9cc],purifier:true,floor:0xc7beb0,pads:true,inlay:['bars',0x54565a],wall:0xe9e8e4,panel:[1.5,.98],skirt:.14,roof:3.2,ceiling:0xdee0e0,
    form:'vault',strips:[.62,4.7],lights:[[1.5,'panel',2.8],[-.6,'panel',2.8]],stairs:-1},
  // Geolpo Bukbyeon: dark slats with cross lights in front of the doors.
  G105:{purifier:true,floor:0xccc3b6,pads:true,wall:0xe8e7e2,panel:[1.5,.75],bond:true,skirt:.14,roof:3.3,ceiling:0xdadcdc,
    form:'slats',lights:[[1.15,'spot',1.6],[2.05,'cross',1.5],[-1.25,'cross',3.6]],niche:true,stairs:1},
  // Sau: one unbroken line of light, downlights over the doors, timber recesses.
  G106:{floor:0xccc2b5,wall:0xe9e8e3,panel:[1.3,.9],bond:true,skirt:.13,roof:3.3,ceiling:0xd7d9da,
    lights:[[1.3,'spot',1.5],[2.6,'line',1],[-1.1,'panel',4.2]],niche:true,stairs:-1},
  // Pungmu: indirect light along the doors, pale battens on the wall side.
  G107:{queue:['line',0x33477f],floor:0xcbc1b4,pads:true,inlay:['squares',0x5a5b5e],wall:0xe5e2da,panel:[1.4,1.1],bond:true,skirt:.14,roof:3.3,ceiling:0xc9cbcd,
    form:'battens',lights:[[2.7,'panel',3.4],[-1.3,'cross',4.6]],glow:['door'],stairs:-1},
  // Gochon: square lights down the middle, dark cross bands on the floor.
  G108:{floor:0xc6bdaf,pads:true,inlay:['bands',0x6a6a6b],wall:0xe6e5e0,panel:[1.5,.8],bond:true,skirt:.14,roof:3.3,ceiling:0xd2d4d4,
    lights:[[1.3,'spot',2],[2.9,'panel',4],[-.7,'spot',2]],glow:['wall'],stairs:1},
  // Gimpo Int'l Airport: like Gochon, with a warmer floor.
  G109:{floor:0xc0b4a6,pads:true,inlay:['bands',0x66625e],wall:0xe5e4df,panel:[1.5,.8],bond:true,skirt:.14,roof:3.3,ceiling:0xd2d4d4,
    lights:[[1.3,'spot',2],[2.9,'panel',4],[-.7,'spot',2]],glow:['wall'],stairs:-1}
}

/** Queue marks on the floor in front of one door. Lengths are estimates. */
export function queueMarks(b:Batch,[kind,color]:NonNullable<Fit['queue']>,d:number,at:(u:number)=>number,f:number){
  if(kind==='line'){
    for(const o of [-.84,-.56,-.28,.28,.56,.84])b.box('paint',d+o,at(2.95),f+.01,1.8,.009,.06,color)
    return
  }
  // Two mats a door, with chevrons that point to the train.
  for(const o of [-.42,.42]){
    b.box('paint',d+o,at(2.95),f+.01,1.8,.009,.62,color)
    const s=Math.sign(at(1)-at(0))
    for(const u of [2.3,2.55])for(const k of [-1,1])b.box('paint',d+o+k*.09,at(u),f+.012,.24,.009,.05,0xe4e9ec,s*k*.8)
  }
}

/** White air purifier against the wall: grille below, two round intakes above. */
export function purifier(b:Batch,d:number,x:number,s:number,f:number){
  const body=tint(0xe6e6e3,1.4),q=x+s*.27
  b.box('paint',d,q,f+.86,.44,1.6,.62,body)
  b.box('paint',d,q-s*.03,f+1.72,.38,.13,.58,body)
  b.box('base',d,q,f+.05,.4,.1,.56,0x303337)
  b.box('base',d,q+s*.222,f+.6,.006,.8,.46,0x6f7579)
  for(let i=1;i<6;i++)b.box('base',d,q+s*.227,f+.2+i*.133,.006,.012,.46,0x3b3f43)
  for(const o of [-.14,.14]){
    b.box('base',d+o,q+s*.224,f+1.36,.01,.2,.2,0x24282d,0,Math.PI/4)
    b.box('base',d+o,q+s*.226,f+1.36,.012,.2,.2,0x24282d)
    b.box('base',d+o,q+s*.234,f+1.36,.01,.1,.1,0x3465a8,0,Math.PI/4)
  }
}
