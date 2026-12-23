import type {Course,Platform} from '../course.ts'
import {spans} from '../scene/bridges.ts'
import {rows as east} from './noise-w1.ts'
import {rows as west} from './noise-w2.ts'
import {rows as gyeongchun} from './noise-w3.ts'
import {rows as cab} from './noise-w4.ts'
import {shared,approach,riverside,viaduct} from './noise-w5.ts'

// Metres above rail, RGB, facing. Dimensions, pitch and paint are visual
// estimates, not construction drawings. A bend starts at the last transom.
type Panel=[top:number,rgb:number,face?:'glass'|'vertical'|'cast'|'mesh'|'corrugated'|'slab'|'pane'|'bars'|'pickets'|'rails'|'creeper'|'smoke'|'slats'|'fluted'|'concrete']
type Point=[out:number,y:number,light:number]
type Strip=[material:string,rgb:number,points:Point[]]
// ngVqFz-l5hg 00:12–19, 00:52. Dedicated bridge panels, numbered
// from the Dangsan platform end. The river channel has no acoustic face.
// Each 5 m vertex is [top, inward return, cross tie height (0 if absent)].
export const dangsan=Array.from({length:1360/5+1},(_,i)=>{
  if(i<=355/5)return [1.63,0,0] // gPu-4oOsXZc 24:15–18, 8NF0WlOcXkQ 460 m from the stop
  const north=i-(1360-240)/5
  if(north<0)return [0,0,0]
  const top=1+4.78*Math.min(1,north/6)
  const bend=.44*Math.max(0,Math.min(1,(north-8)/3))
  return [top,bend,north>=12&&i%4===0&&i<272?8.22:0]
})
function section(panels:Panel[],post=0x737c7b,pitch=3,bend=0,foot=.28){
  const top=panels.at(-1)![0],knee=bend?panels.at(-2)![0]:top
  const strips:Strip[]=[]
  const lean=(y:number)=>!bend||y<=knee?0:-bend*(y-knee)/(top-knee)
  const rail=(y:number,w:number,h:number)=>{
    const x=lean(y)
    strips.push(['steel',post,[[x-w,y-h,.6],[x-w,y,1],[x+w,y,1],[x+w,y-h,.72]]])
  }
  let bottom=foot
  const ribs:[number,number,number,number][]=[]
  for(const [end,color,face] of panels){
    const height=end-bottom
    if(face==='glass'||face==='smoke'){
      strips.push([face==='smoke'?'acrylic-smoke':'acrylic',color,[[lean(bottom),bottom,1],[lean(end),end,1]]])
      rail(bottom,.055,.063)
    }else if(face==='pane'){
      strips.push(['paint',color,[[lean(bottom),bottom,.92],[lean(end),end,1]]])
      rail(bottom,.055,.063)
    }else if(face==='cast'){
      strips.push(['cast-panel',color,[[-.15,bottom,.57],[-.15,.53,.82],[-.15,2.01,1],[-.15,2.13,.72],
        [.15,2.13,.72],[.15,2.01,1],[.15,.53,.82],[.15,bottom,.57]]])
    }else if(face==='corrugated'||face==='slats'){
      // F3u_jO7YET8 08:12: deep folded sheet, not a flat absorber with
      // painted joints. Leave room for the inner flange of the H post.
      const points:Point[]=[]
      const rows=Math.round(height/.19),step=height/rows
      for(let i=0;i<rows;i++){
        const y=bottom+step*i
        points.push([.045,y,.54],[-.051,y+.25*step,.68],
          [-.051,y+.58*step,1],[.045,y+.83*step,.9])
      }
      points.push([.045,end,.54])
      strips.push([face==='slats'?'paint':'steel',color,points])
    }else if(face==='slab'){
      // Plain concrete between ribs, with a thin coping.
      strips.push(['cement',color,[[.1,bottom,.55],[-.06,bottom,.62],[-.06,end-.1,1],[-.14,end-.1,.8],[-.14,end,1.1],[.14,end,1.1],[.14,bottom,.6]]])
    }else if(face==='creeper'){
      // Leaves stand proud of the panel and hang over its top.
      const points:Point[]=[]
      const rows=Math.ceil(height/.8)
      for(let i=0;i<=rows;i++)points.push([-.09-.07*((i*5)%3),bottom+height*i/rows,.62+.38*i/rows])
      strips.push(['creeper',color,[...points,[.02,end+.13,1],[.16,end-.3,.8]]])
    }else if(face==='bars'){
      // Upright bars only, between a low and a top rail.
      rail(bottom+.12,.024,.045)
      ribs.push([bottom+.12,end,lean(bottom),lean(end)])
    }else if(face==='rails'){
      // Thin tubes only, evenly spaced under the top rail.
      const n=Math.max(1,Math.round(height/.42))
      for(let i=0;i<n;i++)rail(bottom+height*i/n+.05,.024,.045)
    }else if(face==='concrete'){
      strips.push(['cement',color,[[0,bottom,.82],[0,end,1]]])
    }else if(face==='fluted'){
      // Painted sheet with upright folds of nearly the same colour.
      strips.push(['paint',color,[[0,bottom,.86],[0,end,1]]])
      ribs.push([bottom,end,0,0])
    }else if(face==='pickets'){
      // Upright pickets between two rails.
      rail(bottom+.13,.024,.044)
      ribs.push([bottom+.05,end,0,0])
    }else if(face==='mesh'){
      for(let y=bottom;y<end;y+=.13)strips.push(['steel',color,[[lean(y),y,.64],[lean(y+.021),y+.021,1]]])
      ribs.push([bottom,end,lean(bottom),lean(end)])
    }else{
      const spacing=face==='vertical'?.85:pitch===2?.23:.51
      const rows=Math.ceil(height/spacing)
      const points:Point[]=[]
      for(let i=0;i<rows;i++){
        const y=bottom+height*i/rows,z=bottom+height*(i+1)/rows
        points.push([lean(y),y,.38],[lean(y)-.026,y+.022,1],[lean(z)-.026,z,.84])
      }
      strips.push(['absorber',color,points])
      if(face==='vertical'){
        const last=ribs.at(-1)
        if(last&&last[1]===bottom&&end<=knee)last[1]=end
        else ribs.push([bottom,end,lean(bottom),lean(end)])
      }
    }
    bottom=end
  }
  const cast=panels[0][2]==='cast'
  rail(top,cast?.19:.103,cast?.11:.088)
  return {strips,ribs,post,pitch,bend,foot,top,knee,cast,setback:bend?3.5:3.16,parapet:0}
}
// EverLine screens stand on its own concrete parapet, whose top is 1.14 m
// above rail. The parapet keeps its line and colour where a screen starts.
function onParapet(panels:Panel[],post:number,bend=0,foot=1.15){
  return {...section(panels,post,2.5,bend,foot),setback:2.5,parapet:0xb6c2cc}
}
function withConduits(profile:ReturnType<typeof section>,bottom:number){
  for(let i=0;i<3;i++){
    const y=bottom+i*.094
    profile.strips.push(['steel',0x424644,[[-.194,y,.46],[-.247,y+.016,.69],[-.247,y+.055,1],[-.194,y+.069,.83]]])
  }
  return profile
}
function curved(paint:number,glass:number,vertical=false,post=vertical?0x4a5966:0x596869){
  return section([[2.1,paint,vertical?'vertical':undefined],[3.19,glass,'glass'],
    [4.25,glass,'glass']],post,2,.32)
}
export const sections={
  bronze:withConduits(section([[3.66,0x6f6660,'vertical']],0xa39b90,2.5),.53),
  bronzeGlass:withConduits(section([[2.78,0x625b56,'vertical'],[3.91,0xc0bab2,'glass'],
    [4.36,0x4b4845]],0x9d978f,2.5,.17),.53),
  cutting:section([[1.68,0x695f55,'vertical'],[2.62,0xaebabc,'glass'],[3.55,0xaebabc,'glass'],
    [3.86,0x655d52]],0x827c75,2.5,.18,.86),
  arch:section([[2.13,0x9e978e,'corrugated'],[3.18,0xb4beb9,'glass'],[6.42,0xaaa399,'corrugated']],0x8a8783,4),
  // Solid parapets of the Chowol viaduct (y1SC3C0GhiI 1122-1134, 1191-1194 s).
  bridgeWall:section([[2.2,0xe0e6ea,'concrete']],0xb9b3a5,10),
  // Plain precast panels outside the loops at Gonjiam (y1SC3C0GhiI 1398-1407 s).
  loopWall:section([[1.5,0xd6dfe5,'concrete']],0xbdbcb6,8,0,-.45),
  // Dense green net on the ground either side of Bubal (y1SC3C0GhiI 2274-2301,
  // 2376-2397 s). Close netting reads as a tinted sheet.
  sheerNet:{...section([[1.95,0x9cc4ac,'glass']],0x86b8a0,3,0,.12),parapet:0xbdb8ac},
  // Bank in front of the tunnel past Samdong (y1SC3C0GhiI 540-555 s). A low
  // dark mesh, then clear panes between grey posts.
  bankMesh:{...section([[1.15,0x59636e,'smoke']],0x929da2,2.5,0,.3),parapet:0xb9b3a5},
  bankGlass:{...section([[1.55,0xa7b3b8,'glass'],[2.95,0xa7b3b8,'glass']],0xa9b3b8,2.5,0,.35),parapet:0xb9b3a5},
  // Upright pale grey sheets on the bank west of Omokcheon (9Ea7jFvnkZQ 18 s).
  fold:section([[2.6,0xb3b6ba,'fluted']],0xa9adb1,4),
  frost:section([[1.81,0xe0dfd6],[2.97,0xb6c2c1,'glass'],[3.20,0xadaca8]],0xa6a49f,3),
  frostLow:section([[1.69,0xdddcd5],[2.26,0xb6c2c1,'glass']],0xabada8,3),
  slate:section([[3.19,0x798395]],0x737778,3),
  slateGlass:section([[1.44,0x798395],[2.49,0xbec4c4,'glass'],[3.19,0x70788c]],0x777f87,3),
  // On a concrete wall as high as the cab window (te6Zs1Dt26g 2499–2511 s).
  stoneRib:section([[5.9,0xbcb1a2,'vertical']],0xd8d2c5,2.5,0,2.45),
  cutTiers:section([[2.35,0xb4bbc1,'concrete'],[5.4,0xaab1b7,'concrete']],0xb7b4ab,4),
  stepped:section([[1.93,0xa29d94],[3.43,0xb7b3a6]],0x837c72,5),
  // Tall green mesh on a pale concrete base before the Wanggil portal.
  wireFence:section([[1.02,0xd6cebd],[3.3,0x3f9c62,'mesh'],[3.62,0x3f9c62,'mesh']],0x3f9c62,2.5,.3),
  // The same with a coil of razor wire along the top.
  wireCoil:section([[1.02,0xd6cebd],[3.3,0x3f9c62,'mesh'],[3.62,0x3f9c62,'mesh']],0x3f9c62,2.5,.3),
  // Between Sangnoksu and Banwol: a thin green net between pale posts on the
  // viaduct, and a stained wall on one side in front of the tunnel.
  greenNet:section([[.3,0x98958c,'slab'],[1.95,0x5b9a76,'mesh']],0xc4c8c5,2),
  stained:section([[1.35,0xc4bdac,'slab'],[5.2,0xe0d9c8,'slab']],0xb5ae9d,12),
  // A plain cast wall, its top just above the driver's eye, on the grass
  // between the two bores before Wondang. yHWBW80aEOk 453-456 s.
  plainWall:section([[2.5,0xb9b0a4,'slab']],0xa79e92,8),
  // Low pale concrete with a coping: before the bore past Wondang and beside the
  // depot at Jichuk.
  lowPale:section([[1.5,0xbdb09c,'slab']],0xaca08d,5),
  // Opposite that wall the net is green all over, posts included.
  greenFence:section([[.3,0x98958c,'slab'],[1.7,0x4f8f68,'mesh']],0x4f8f68,2),
  // EverLine, RPyeaOIIqRE and Jt-wJk5vgaQ in opposite directions.
  parapetRib:onParapet([[3.05,0x7c8987,'fluted']],0x8b9795),
  // Fence on the ground beside a low kerb, its tips bent away from the track.
  fieldFence:onParapet([[1.71,0x94c97c,'mesh'],[2.11,0x94c97c,'mesh']],0x9bc988,-.42,.12),
  // Grey fence below the cut slope before Chodang, bent in at the top.
  slopeFence:onParapet([[2.35,0x82938a,'mesh'],[2.85,0x82938a,'mesh']],0x8d9b95,.34,.42),
  // Pale pickets on a low kerb beside the road at Gangnam University.
  picketFence:onParapet([[1.32,0xc6cbca,'pickets']],0xbcc2c1,0,.34),
  parapetMesh:onParapet([[2.4,0x7fae68,'mesh']],0x84b56c),
  parapetClear:onParapet([[1.87,0x8f866f,'smoke']],0xaeb1ae),
  parapetPale:onParapet([[1.87,0xbcbfc0]],0xaeb1ae),
  foldedClear:onParapet([[1.87,0x8a7c5c,'smoke'],[3,0xf2efe6,'slats']],0xaeb1ae),
  foldedPale:onParapet([[1.87,0xbcbfc0],[3,0xf2efe6,'slats']],0xaeb1ae),
  topMesh:section([[2.24,0xa09b93],[3.5,0x65846d,'mesh']],0x70786f,3),
  // Heights of these three were read against the rail gauge in the front view.
  // Two rows of milky panes, and a clear one leaning in on top.
  skyGlass:section([[1.85,0xc0d3d4,'pane'],[2.85,0xa3cec9,'pane'],[3.4,0xc3d0d2,'glass']],0x818d91,2.5,.3,.61),
  greyBands:section([[1.52,0xcacbc6],[1.68,0x868887],[2.9,0xc4c5c1]],0x898d8e,3),
  greyLow:section([[1.75,0xc4c5c1]],0x898d8e,3),
  grey:section([[3.18,0xb8b6ac]]),
  sand:section([[4.15,0xc5af91]]),
  tan:section([[1.7,0xb3a496,'vertical'],[3.4,0xb3a496,'vertical']],0x8b8176,2),
  mint:section([[1.27,0x468d74],[1.91,0x98b8b2,'glass'],[3.5,0x6eaa54]]),
  glass:section([[1.91,0xb1b6b4],[3.18,0x7d9f9e,'glass']]),
  // Daerim to Sindorim: pale boards under two rows of clear panes, with a
  // dark post every 2 m. Heights are read against the cab eye level.
  tallPane:section([[2.55,0xc6c3bc,'pane'],[3.55,0xaab8b8,'glass'],[4.55,0xaab8b8,'glass']],0x686c6c,2),
  concrete:section([[2.21,0x999d9c,'cast']],0xc7c7bb,4),
  hood:section([[1.73,0xd5a135],[3.18,0x7d9f9e,'glass'],[4.7,0x7d9f9e,'glass'],[5.56,0x92abad,'glass']],0x656e68,3,.48),
  stripe:section([[1.23,0xc7b596],[2.25,0x2f6259],[4.4,0xc7b596]]),
  silver:curved(0xc1c2bc,0x9fb4b8,false,0x868b8a),
  // Milky blue-green sheets over pale grooved boards east of Konkuk Univ.
  // (8NF0WlI 2055 s). A few cream sheets in between are left out.
  cream:section([[2.1,0xc9c4b7],[3.19,0xb6cec4,'pane'],[4.25,0xb0cdc6,'pane']],0x6c7474,2,.32),
  hanyang:withConduits(section([[3.33,0xa6c2bf,'glass'],[4.32,0xa6c2bf,'glass']],0x596969,2,.31,2.27),.21),
  riverLow:section([[1.54,0x958e82,'vertical']],0x716e66,2.4),
  jamsillaru:withConduits(section([[4.17,0xc8cdcc,'corrugated']],0x9ca4a6,2),.72),
  teal:curved(0xc1c2bc,0x46a9cc,false,0x7b8484),
  ivory:curved(0xd6d6c9,0xb9b5a0,true),
  blue:curved(0xe2e2dc,0xa9bbc0,true,0x868b8a),
  // Seongsu branch viaduct: a low parapet and higher ribbed panels.
  parapet:section([[1.3,0xa39a8d,'slab']],0x958c80,5),
  precast:section([[2.4,0xc2beb6,'slab']],0x9d998f,2.5),
  louver:section([[2.3,0x8b9084]],0x7b7f75,2.5),
  // Beside the depot east of Sindap: a kerb, tall grooved sheets on a
  // concrete foot, then masonry under pale boards (0bzcHL 111-126 s).
  curb:section([[.05,0x8f897d,'slab']],0x8f897d,5,0,-.45),
  greyTall:section([[.72,0x8d877c,'slab'],[3.75,0x8f8c8f]],0x77757a,2.5,0,-.45),
  masonry:section([[1.95,0x7d6f64],[3.45,0xdce1de,'pane']],0xa9aca6,2.5,0,-.45),
  low:section([[1.75,0xc8cac4]],0x949894,2),
  lowSand:section([[1.76,0x9e9489,'vertical']],0x766d64,2),
  upright:section([[1.68,0x9eb9bf,'glass'],[2.86,0x9eb9bf,'glass'],[4,0x9eb9bf,'glass']],0x838c8e,2,0,.61),
  lattice:section([[2,0x9eb9bf,'glass'],[2.9,0x9eb9bf,'glass'],[3.75,0x9eb9bf,'glass']],0xa0aea6,3,.42,.34),
  opaque:section([[3.25,0xd5d5c9,'vertical'],[4.15,0xd5d5c9,'vertical']],0x7e888c,2,.36),
  beige:section([[3.25,0xcabcaa,'vertical'],[4.15,0xcabcaa,'vertical']],0x847d72,2,.36),
  charcoal:section([[2.85,0x646664]],0x535558,2),
  rainbow:section([[1.56,0x72a8c8],[2.23,0xb3cd74],[3.37,0x94b6b3,'glass'],[3.75,0x699d6f]],0x6c8375,2.5,0,1),
  folded:section([[1.6,0x55805e],[3.3,0x769594,'glass'],[4.35,0xb8ce87,'vertical'],
    [5.3,0xa8c27e,'vertical']],0x62726a,2.5,.5),
  pale:section([[3.34,0xbace9d,'vertical'],[4.27,0xbace9d,'vertical']],0x71836c,2.5,.35),
  clear:section([[1.2,0x83ac66,'vertical'],[2.5,0xa4b6b4,'glass'],[3.8,0xa4b6b4,'glass'],
    [5.1,0xa4b6b4,'glass'],[6.3,0xa4b6b4,'glass'],[6.6,0x799c67]],0x828d85,2.5),
  lowGlass:section([[.94,0x83ac66],[1.92,0xa4b6b4,'glass'],[2.9,0xa4b6b4,'glass']],0x59705e,2.5),
  lime:section([[1,0x89afbe,'vertical'],[1.87,0x84a579,'vertical'],[2.76,0xbaca9f,'vertical'],
    [3.38,0xabbcb6,'vertical'],[4.3,0xb9ca8d,'vertical']],0x889488,2.5),
  pastel:section([[1.1,0x95bcca],[1.93,0xbaca8e],[2.76,0xd1d8c1],[3.55,0x75a880]],0x718076,2.5,.29),
  meadow:section([[1.74,0x97bf78,'vertical'],[2.65,0xabc3b7,'glass'],[3.56,0xabc3b7,'glass'],[3.87,0x9abd76]],0x658069,2.5),
  greenBand:section([[1.62,0xb4bab5],[2.18,0x82cb88],[3.05,0xbcc1bb]],0x9aa29d,2.5),
  // Creeper over a tall screen, and over a chain-link fence (Seobinggo).
  ivyWall:section([[4.9,0xffffff,'creeper']],0x4d5a3c,5),
  // Behind a belt of saplings past Ichon (59654-59656), bare concrete below
  // the hanging shoots at first.
  ivyHung:{...section([[2.1,0xd2cec2,'slab'],[4.2,0xffffff,'creeper']],0x4d5a3c,5),setback:7.2},
  ivyHedge:{...section([[4.6,0xffffff,'creeper']],0x4d5a3c,5),setback:7.2},
  ivyFence:section([[1.7,0xffffff,'creeper']],0x55653f,5,0,-.42),
  ivyBank:section([[2.3,0xffffff,'creeper']],0x55653f,5,0,-.42),
  twinRail:section([[.72,0xb6bcbd,'rails']],0xa9b0b1,2,0,-.12),
  whiteRail:section([[.22,0xe3e6e2],[1.4,0xe9ebe8,'rails']],0xe3e6e2,2.5,0,-.42),
  lowFence:section([[1.6,0x5f8068,'mesh']],0x70876f,2.5,0,-.42),
  bars:section([[1.05,0x9a9f9f,'bars']],0x8b9090,2,0,-.2),
  ivy:section([[2.95,0xffffff,'creeper']],0x55653f,2.5),
  plank:section([[3.02,0xaca89b,'vertical'],[3.42,0xb7b3a6,'vertical']],0x9b988d,2.5,.2),
  plankGreen:section([[2.3,0xb3b0a4,'vertical'],[2.52,0x79bd93,'vertical'],[3.42,0xb3b0a4,'vertical']],0x9b988d,2.5),
  creamGreen:section([[2.25,0xd3d5c2,'vertical'],[2.62,0x8bcb7a,'vertical'],[3.42,0xd3d5c2,'vertical']],0xb9bdac,2.5),
  greenShed:section([[3.2,0x2b8574,'vertical'],[3.44,0x37907f]],0x256f62,5),
  mosaic:section([[1.64,0x85aa70],[2.51,0xc9c7a4],[4.15,0x8fbfc5]],0x50585b,2),
  ansanBands:section([[.62,0xb4b5af],[.84,0x86d8c6],[1.02,0xa3e0b0],[1.24,0xd6eaa6],[1.5,0x9fd070],[1.66,0xdfe9cf],[1.8,0xa4a8a6]],0x9da2a1,2.5),
  mesh:section([[2.3,0x899192,'mesh']],0x666f72,2.5),
  // Between Guro and Sindorim: green panels in pale frames above the shrubs.
  greenPanel:section([[1.05,0xb7b9b1],[3.62,0x2f8a67,'vertical']],0xdfe2dc,2.5),
  blockWall:section([[2.08,0xa9a69c]],0x8f8c83,4,0,.1),
  greenMesh:section([[2.3,0x588369,'mesh']],0x466750,2.5),
  // Gyeongchun Line east of Sinnae, xd6NO3G6Lh8. Heights are scaled from
  // the horizon in the front window, taking the eye 2.8 m above the rail.
  pipeRail:section([[1.18,0xb4bcbd,'rails']],0x9ba4a5,2,0,.06),
  waveRail:section([[.24,0xdcdcd4,'slab']],0xdcdcd4,4,0,.1),
  balustrade:section([[.18,0xd9d6c9,'slab'],[1.02,0xe3e0d4,'vertical'],[1.2,0xe8e6db,'slab']],0xd9d6c9,2.5,0,.06),
  railGlass:section([[1.28,0xe0e2d8,'slab'],[2.25,0xa9b4b3,'glass'],[3.35,0xa9b4b3,'glass']],0xc3c8c5,2.5,.3),
  greyGlass:section([[.62,0xb9bcb6,'slab'],[1.7,0x8d9a9f,'glass'],[2.8,0x8d9a9f,'glass'],[3.9,0x8d9a9f,'glass']],0xa9b0b0,2.5,.42),
  blueCurl:section([[1.35,0x5f8fc6,'vertical'],[2.95,0x9dc0da,'vertical'],[4.5,0x6f9488,'vertical']],0x5d6d70,2.5,.6),
  blueBand:section([[1.6,0x5d90d2,'vertical'],[3.3,0xa6c6e4,'vertical'],[4.1,0xb3cfe8,'vertical']],0x8b98a0,2.5,.3),
  mintGlass:section([[1,0x5da67e,'vertical'],[2.1,0xb2bcb8,'glass'],[3.4,0xb2bcb8,'glass']],0xa3aaa7,2.5,.34),
  capGlass:section([[1.05,0x4f8b66,'vertical'],[2.45,0xaab5b2,'glass'],[3.55,0x8fa394,'vertical']],0x8e9893,2.5,.46),
  frostRail:section([[.3,0x9b988d,'slab'],[1.95,0xc9d0d1,'glass']],0x8d9594,2.5,0,.06),
  frameGlass:section([[.5,0x6f716c,'slab'],[1.45,0x9fa8a8,'rails'],[2.6,0xa7b4b6,'glass'],[4.15,0xa7b4b6,'glass']],0x949d9f,2.5,.5),
  tanGlass:section([[1.5,0xd8d5c9,'vertical'],[3.4,0xa7987c,'smoke']],0x8c8b86,2.5),
  greenRail:section([[1.65,0x319a69,'rails'],[3.3,0xb3c2bd,'glass']],0x8fa79b,2.5,0,.06),
  limeGreen:section([[1.4,0x3f9c76,'vertical'],[2.7,0x9fca52,'vertical']],0x7f9b7a,2.5),
  limeGlass:section([[1.05,0x43966f,'vertical'],[2.55,0xa6b3b1,'glass'],[4.2,0x93cb52,'vertical']],0x7e9b80,2.5),
  limeTeal:section([[1.2,0x6cbca4,'vertical'],[3.5,0xb7cf5c,'vertical'],[4.9,0x92d0cd,'vertical']],0x8aa79a,2.5),
  limeTall:section([[1.1,0x4f8fc9,'vertical'],[2.35,0x5f9d55,'vertical'],[4.6,0x9cc56a,'vertical'],[6.2,0xa9c98a,'vertical']],0x7f8f78,2.5,.5),
  tealGlass:section([[1.6,0x6f9f4c,'vertical'],[3.5,0x62c0bf,'glass'],[5.4,0x62c0bf,'glass']],0x4f6b66,2.5),
  tealLime:section([[1.3,0x4d8a62,'vertical'],[2.95,0xa9cb52,'vertical'],[4.2,0x5fa79f,'glass'],[5.4,0x5fa79f,'glass']],0x57736c,2.5),
  blueGreen:section([[1.2,0x4f82b6,'vertical'],[2.6,0x5c9868,'vertical'],[4.4,0xa3b4ab,'vertical']],0x74827e,2.5,.36),
  bandLow:section([[.9,0x3f84d2],[1.9,0x5cab74],[2.9,0x7fb8bc]],0x71807c,2.5),
  meadowTall:section([[1.25,0x74a878,'vertical'],[2.55,0xa9b3b2,'glass'],[3.9,0xa9b3b2,'glass'],[5.6,0xa6b6a3,'vertical']],0x7b8a80,2.5,.7),
  louverMesh:section([[3.7,0x74777b,'vertical'],[4.5,0x74777b,'mesh']],0x606367,2.5),
  ribWall:section([[2.75,0x9b958a,'vertical'],[3.3,0x9b958a,'vertical']],0x86817a,2,.28),
  ribBeige:section([[2.8,0xcabba3,'vertical'],[3.3,0xcabba3,'vertical']],0x8d857a,2,.28),
  // Sindorim towards Daebang, left side (vVKWyFbRGKY 3300-3610 s): blue
  // sheets under pale ones, a coped concrete wall, a low green fence with a thick grey rail, and
  // green panels crossed by a paler band.
  bluePale:section([[1.9,0x5f7f9f],[4.3,0xa3b0bd]],0x8d979e,3),
  copedWall:section([[2.5,0xdcdad2,'slab']],0xb9b6ac,8),
  fenceRail:section([[.92,0x35895f],[1.12,0x9da5a6]],0x8b9392,2,0,-.2),
  greenRail:section([[.92,0x35895f],[1.12,0x9da5a6]],0x8b9392,2,0,-.2),
  // East of Singil beyond the main line (#41125): green below, clear in the
  // middle and pale green along the top, on a low concrete base.
  greenPane:section([[1.02,0x1f8a5c],[1.62,0xb9c9c4,'glass'],[1.98,0x86cf7c]],0xd3d8d2,3),
  greenPlaid:section([[.95,0x2f8f6b],[1.55,0x7cc4a4],[2.6,0x2f8f6b]],0x5f8f7c,2.5)
}
type Style=keyof typeof sections
export type NoiseRow=[route:string,from:string,to:string,start:number,end:number,side:-1|0|1,style:Style]
export type NoiseRun={first:number,last:number,side:number,style:Style}
// DRWXtPhUCZU 05:24–06:36: a broad sill, twin rails at eye level and a top
// pane that leans in, on pale posts. Heights are scaled from the car window.
{
  const {strips}=sections.lattice,rgb=0xa0aea6
  strips.push(['steel',rgb,[[-.15,1.84,.62],[-.15,2.1,.94],[.05,2.1,1],[.05,1.84,.7]]],
    ['steel',rgb,[[-.12,2.68,.6],[-.12,2.79,.95],[.05,2.79,1],[.05,2.68,.7]]],
    ['steel',rgb,[[-.12,2.85,.6],[-.12,2.97,.95],[.05,2.97,1],[.05,2.85,.7]]])
}
const surveyed=[...east,...west,...gyeongchun,...cab,...riverside,...approach,...viaduct,...shared]
type Runs=Record<string,[number,number,-1|0|1,Style][]>
const cache=new WeakMap<Course,NoiseRun[]>()

// Project the map pin onto the smoothed tangent at the loop seam.
export function centre(c:Course,p:Platform){
  if(!c.closedCircuit||p.index!==0&&p.index!==c.stations.length-1)return p.d
  const f=c.frame(p.d)
  return p.d+(p.stop.x-f.x)*f.dx+(p.stop.y-f.z)*f.dz
}

// Work in station pairs on the actual directional path: K2 rotates at the
// chosen departure, and the two tracks don't have identical chainages.
export function noiseRuns(c:Course,legacy:Runs){
  const saved=cache.get(c)
  if(saved)return saved
  const key=c.line?.code??'K1'
  const rows=surveyed.filter(([line])=>line===key||line==='Kf'&&key==='KfG')
  const cuts=c.track&&!key.startsWith('Kf')?spans(c).map(({a,b})=>[a,b]):[]
  c.track?.zones.forEach(([a,buried],i,zones)=>{
    if(buried)cuts.push([a-4,(zones[i+1]?.[0]??c.length)+4])
  })
  const result:NoiseRun[]=[]
  for(const [i,p] of c.stations.entries()){
    const q=c.stations[i+1]
    if(!q)break
    for(const dir of [1,-1]){
      const [a,b]=dir>0?[p,q]:[q,p]
      const from=a.stop.name,to=b.stop.name
      const runs:Runs[string]=[]
      for(const [,u,v,...run] of rows)if(u===from&&v===to)runs.push(run)
      if(/^(K1[SDG]?|KcS?|Ke|Ki|Kd|KfG?)$/.test(key))runs.push(...legacy[from+' '+to]??[])
      for(const [start,end,side,style] of runs){
        const x=centre(c,a),y=centre(c,b)
        const at=(f:number)=>x+(y-x)*f
        const first=Math.max(p.d,Math.min(x,y))+p.half+6
        const last=Math.min(q.d,Math.max(x,y))-q.half-6
        let pieces=[[Math.max(first,at(dir>0?start:end)),Math.min(last,at(dir>0?end:start))]]
        for(const [lo,hi] of cuts)pieces=pieces.flatMap(([x,y])=>
          hi<=x||lo>=y?[[x,y]]:[[x,lo],[hi,y]].filter(([u,v])=>v>u))
        for(const [x,y] of pieces)if(y>x)
          result.push({first:x,last:y,side:side===0?0:side*dir*c.layoutSign((x+y)/2),style})
      }
    }
  }
  cache.set(c,result)
  return result
}
