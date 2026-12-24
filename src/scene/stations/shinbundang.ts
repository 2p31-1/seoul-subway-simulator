import type {Fit} from './fitout.ts'

// Shinbundang platforms below ground. docs/seoul-shinbundang-platforms.md
// lists the photographs. White enamel panels, thick round columns and polished
// pale granite are common to the line. The 2011 stations between Gangnam and
// Jeongja have dark bars in the floor. Sizes are estimated from the doors.
const base:Fit={
  floor:0xb9b4ae,pads:true,pad:0xe9cdf0,wall:0xe9e9e6,panel:[1.2,.62],joint:0x85868a,skirt:.16,roof:3.24,ceiling:0xe2e3e2,
  lining:[0xecedec,true],lights:[[1.35,'spot',1.6],[2.45,'cross',2.4],[-1.3,'cross',4.8]],wells:16,
  bench:[0xc6a983,0xa9aaa8],
  // Close rows of deep columns between the tracks, seen from the cab.
  median:{form:'slab',length:1,pitch:3,color:0x8f8b80}
}
// Bare concrete closes the space above the doors (cab video, 276 to 1119 s).
const early:Fit={...base,inlay:['long',0x5b5c5e],shell:0x8a877f}
// Smoke glass before the stairs: photographs 119, 6425, 6779, 34177 and 41845.
// Guide lines to the stairs: 6435, 6779, 6788 and 30730.
// Pairs of tubes end to end over the wide aisle behind the columns.
const paired:Fit['lights']=[[1.35,'spot',1.6],[5.05,'cross',3.6],[6.3,'cross',3.6]]
// The southern stations have one row on each side of the columns.
const split:Fit['lights']=[[1.35,'spot',1.6],[2.35,'cross',2.4],[5.6,'cross',2.4]]
const southern:Fit={...base,inlay:['long',0x6b6c6d],lights:split}
const thick={r:.64,pitch:9.6,color:0xe6e6e3,u:3.3,base:0x9a9b9b,style:'rings' as const,bare:true}
const yellow=0xd9a51c
// Panels at the stairs of the two stations of 2022 (photographs 24110 and 31965).
const amber=0xe0921f
export const shinbundang:Record<string,Fit>={
  // Sinsa and Sinnonhyeon opened in 2022, with columns only near the stairs.
  D04:{...base,columns:{...thick,pitch:19.2}},
  // One wide island at Nonhyeon. Broad white columns stand in two rows with a
  // line of benches between them (photographs 7472, 25023 and 41848).
  D05:{...base,smoke:true,lights:[[1.35,'spot',1.6],[2.5,'cross',2.4]],columns:{...thick,r:.7,pitch:8.4,twin:2.25},exitCorner:amber},
  // Sinnonhyeon has one wall between the tracks instead. A round
  // column by the aisle is in photograph 24423; its place is assumed.
  D06:{...base,smoke:true,columns:{...thick,sparse:true},exitCorner:amber,median:{form:'wall',length:0,pitch:0,color:0x8f8b80}},
  D07:{...early,lights:paired,columns:thick},
  D08:{...early,lights:paired,columns:thick},
  // Wall reliefs of plum trees between the magenta name panels.
  D09:{...early,lights:paired,columns:{...thick,exit:yellow},forest:true},
  D10:{...early,smoke:true,lights:paired,blind:[14,0x8a877f],columns:{...thick,exit:yellow}},
  D11:{...early,lights:paired,columns:thick},
  // A narrow gallery in front of a long bare wall. Only the stairs have
  // columns, and those are yellow (photograph 6425).
  D12:{...early,smoke:true,columns:{...thick,exit:yellow,sparse:true},blind:[14,0x8f8c80,true]},
  D13:{...base,guide:true,inlay:['long',0x6b6c6d],lights:[[1.35,'spot',1.6],[2.7,'cross',1.9]]},
  // The southern extension of 2016 marks its stairs with yellow columns.
  D14:{...southern,columns:{...thick,exit:yellow}},
  D15:{...southern,smoke:true,guide:true,columns:{...thick,exit:yellow}},
  D16:{...southern,guide:true,columns:{...thick,exit:yellow}},
  D17:{...southern,guide:true,columns:{...thick,exit:yellow}},
  D18:{...base,columns:{...thick,exit:yellow}}
}
