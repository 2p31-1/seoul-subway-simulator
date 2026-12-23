import type {Course,Platform} from '../../course.ts'
import {fitOut,type Plan,type Style} from './fit-out.ts'
import {islands} from './incheon1-islands.ts'

// Three fit-outs stand on the underground part of Incheon Line 1.
// The section of 1999 (Bakchon to Dongmak) has glazed tile or enamel walls,
// a rounded hood above the screen doors and twin tubes along its upper edge.
// Songdo (from Campus Town, 2009) has flat hoods, enamel or granite walls and
// coloured posts with steel rings. The Geomdan extension of 2025 has large
// white panels above a grey dado, square panel lights and blue ceiling tiles.
// The plan keeps what the photographs linked from the survey show to differ.
// Dimensions are estimated from doors, people and tile pitch.
const azure=0x8dbede,navy=0x36577d
const plans:Record<string,Plan>={
  // Geomdan extension
  I107:{wall:'panel',stripes:[[0,.62,0x8f9092]],lamps:[['disc',.9,2.8],['square',2.3,3.6],['square',4.7,3.6]],ceiling:'panel',field:0x7f9fca,floor:'chips'},
  I108:{wall:'panel',stripes:[[0,.62,0x8f9092]],lamps:[['disc',.9,2.8],['square',2.3,3.6],['square',4.7,3.6]],ceiling:'panel',field:0x7f9fca,floor:'chips'},
  I109:{wall:'panel',stripes:[[0,.62,0x8f9092]],lamps:[['disc',.9,2.8],['square',2.3,3.6],['square',4.7,3.6]],ceiling:'panel',field:0x7f9fca,floor:'chips'},
  // 1999
  I112:{wall:'tile',color:0xd4ddd3,stripes:[[-1.4,1.9,0x7fae98]],posts:{kind:'tile',color:0xddd8d2,bond:true,base:0xa9abaa},lamps:[['long',3.4,4.8]],ceiling:'panel',trim:0x6e9a80},
  I113:{wall:'tile',color:0xe4e1d3,stripes:[[.13,.23,0xc9ba55]],motif:'drip',lamps:[['cross',2.7,2.8]],ceiling:'slats'},
  I114:{wall:'tile',color:0xd8cda2,motif:'crosses',lamps:[['long',5,2.4]],ceiling:'panel',trim:0x4c4f4c},
  I115:{wall:'tile',color:0xdcd3a8,motif:'steps',lamps:[['long',5,2.4]],ceiling:'panel'},
  I116:{wall:'tile',color:0xdcdfdd,posts:{kind:'tile',color:0xe2e5e3,halo:0x9a7f74,crown:true},lamps:[['cross',2.6,5.6]],ceiling:'slats',floor:'studs'},
  I117:{wall:'tile',color:0xdcdcda,motif:'plaid',lamps:[['long',5.1,2.4]],ceiling:'slats',floor:'diamonds'},
  I118:{wall:'tile',color:0xd5ddd8,motif:'tees',posts:{kind:'tile',color:0xc6d5cf},lamps:[['long',5,2.4]],ceiling:'slats'},
  I119:{wall:'tile',slats:true,color:0xd2c194,lamps:[['cross',2.8,2.8]],ceiling:'domes'},
  I120:{wall:'granite',color:0xc3bbb1,stripes:[[1.9,.164,navy]],motif:'deltas',lamps:[['cross',2.4,4.2],['long',5,2.4]],ceiling:'domes',floor:'gems',ads:true},
  I121:{wall:'panel',color:0x3d8fc2,curved:true,motif:'arcs',tones:[0x83bfd6,0x90c9db,0xd9e2dd,0xd5dcd6],ledge:true,lamps:[['cross',2.7,3.4]],ceiling:'coffers'},
  I122:{wall:'panel',color:0xdfc391,ledge:true,curved:true,motif:'arcs',tones:[0xe9e5d8,0xdcdcd2,0xcfc668],lamps:[['cross',2.7,3.4]],ceiling:'coffers',cowls:true},
  I123:{wall:'panel',color:0xdfe2dd,curved:true,motif:'bows',lamps:[['cross',2.8,2.4]],ceiling:'panel'},
  I124:{wall:'granite',color:0xaaa298,posts:{kind:'chamfer',color:0xaaa197},lamps:[['long',5,2.4]],ceiling:'slats',lane:2.9},
  I125:{wall:'tile',color:0xe3e2de,posts:{kind:'enamel',color:0xe1e3df},lamps:[['cross',2.8,5.6],['long',5,2.4]],ceiling:'panel',ads:true},
  I126:{wall:'panel',color:0xe6e9e3,stripes:[[.13,.77,0x9fd0bf]],posts:{kind:'enamel',color:0x8fcab8},lamps:[['cross',2.8,2.8],['long',5,2.4]],ceiling:'panel',trim:0x2f3a36,ads:true},
  I127:{wall:'panel',color:0xe0e2df,posts:{kind:'enamel',color:0xdadad7},lamps:[['long',5,2.4]],ceiling:'panel'},
  I128:{wall:'tile',color:0x9fb9ca,stripes:[[.9,.46,0xe2e4e0],[1.72,.23,0xe2e4e0]],lamps:[['long',5.1,2.4]],ceiling:'panel'},
  I129:{wall:'panel',color:0x9db7a0,posts:{kind:'tile',color:0xd6ccc8,stripes:[[.92,.69,0xaf8d83]],halo:0xa98a78},lamps:[['long',3.2,2.4]],ceiling:'panel',trim:0x56705f},
  I130:{wall:'tile',color:0xdfe3df,stripes:[[.92,.23,azure],[1.38,.23,azure]],posts:{kind:'enamel',color:0xa4998e},lamps:[['long',5,2.4]],ceiling:'panel',trim:0x9aa28f},
  I131:{wall:'tile',color:0xe0e0d8,stripes:[[.69,.115,0x4f9f92],[1.38,.115,0x4f9f92],[2.07,.115,0x4f9f92]],lamps:[['cross',2.8,2.8],['cross',4.7,2.8]],ceiling:'panel',field:0xc9b23c},
  I132:{wall:'panel',color:0xa3b39f,posts:{kind:'tile',color:0xd8bf5a,fine:true,zigzag:0x6ba3cc},lamps:[['long',3.3,4.8]],ceiling:'panel',trim:0x596055,floor:'bars',inlay:0xa38474},
  // Songdo
  I133:{wall:'panel',color:0xdad7cf,posts:{kind:'mosaic',color:0x9c9985},lamps:[['cross',1.6,2.8],['cross',3.6,2.8]],ceiling:'panel',floor:'bars'},
  I134:{wall:'panel',color:0xe2e1dd,posts:{kind:'enamel',color:0xbc8c92,rings:true,sash:0xbfa34b},lamps:[['long',1.5,2.8],['long',2.4,2.8],['long',4.8,2.8]],ceiling:'panel',floor:'bars'},
  I135:{wall:'panel',color:0xd9d6d1,posts:{kind:'enamel',color:0x4c74a0,rings:true,sash:0xa16b35},lamps:[['cross',1.8,2.8],['cross',3.4,5.6]],ceiling:'panel',floor:'bars'},
  I136:{wall:'granite',color:0xb9b5ac,posts:{kind:'enamel',color:0xd7a857,rings:true},lamps:[['cross',1.8,2.8],['cross',3.4,5.6]],ceiling:'panel',floor:'bars'},
  // Dark slate crossed by bright steel strips, with paler piers (#34585,
  // #33121), and square orange posts (#18813). Round ones stand in the hall.
  I137:{wall:'granite',color:0x515257,pier:0xb6b4aa,stripes:[.5,1.05,1.6,2.15,2.7].map(h=>[h,.045,0xb9bcbe] as const),posts:{kind:'panel',color:0xbd6a40,rings:true,sash:0xa3a24f,base:0x9b9d9e},lamps:[['cross',1.8,2.8],['cross',3.4,5.6]],ceiling:'panel',floor:'bars'},
  I138:{wall:'panel',color:0xa9a8a2,posts:{kind:'enamel',color:0x5476ab,rings:true,sash:0xb2c6bc},lamps:[['short',2,3.4]],ceiling:'panel',floor:'bars'},
  I139:{wall:'panel',color:0xdedcd8,stripes:[[0,.62,0x55575a]],lamps:[['disc',.9,2.8],['cross',2.3,2.8]],ceiling:'panel'}
}
export const incheon1Underground=(c:Course,st:Platform)=>
  c.line.code==='Ka'&&!st.outside?plans[st.stop.code]:undefined


export const incheon1Bank=36
const places={bank:incheon1Bank,maps:[-9.4,12.2],seats:[-61,-14.6,-3.6,7.4,61.6],ads:[-65.5,16,-22.2,66.4],
  fire:[-20.3,21.6],vend:[5.6],doors:[-70.4,70.4]}
const names=[-57.6,-18.4,3.1,19.2,58.4],signs={platform:[-61.6,-5.2,14.8,56],exit:[-50.6,-22.2,22.2,50.6],led:[-54.4,-11,8.6,53.2]}
// The tall navy panel of 1999 stands on the skirting; later boards hang at
// eye level.
const first:Style={...places,hood:'tubes',plaque:{at:names,w:1.09,h:2.18,y:1.27,back:0xaeb2b7,tall:true},signs:{...signs,dark:0x696b6e,width:1.7,tall:.44,deep:.3}}
const later:Style={...places,hood:'flat',plaque:{at:names,w:1.36,h:1,y:1.55,back:0x34363a},signs:{...signs,dark:0x2b2b31,width:2.9,tall:.36}}
type Rest=Parameters<typeof fitOut>
export function incheon1Interior(b:Rest[0],st:Platform,aprons:Rest[2],labels:Rest[3],a:number,z:number,f:number,y:number){
  const n=Number(st.stop.code.slice(1))
  const style=n>=112&&n<=132?first:later,draw=st.layout==='island'?islands:fitOut
  draw(b,st,aprons,labels,a,z,f,y,plans[st.stop.code],style)
}
