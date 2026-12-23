import type {Course,Platform} from '../course.ts'
import {spans} from '../scene/bridges.ts'
import {rows as east} from './noise-w1.ts'
import {rows as west} from './noise-w2.ts'
import {rows as gyeongchun} from './noise-w3.ts'
import {rows as cab} from './noise-w4.ts'

// Metres above rail, RGB, facing. Dimensions, pitch and paint are visual
// estimates, not construction drawings. A bend starts at the last transom.
type Panel=[top:number,rgb:number,face?:'glass'|'vertical'|'cast'|'mesh'|'corrugated'|'smoke'|'slats'|'fluted'|'concrete'|'bars']
type Point=[out:number,y:number,light:number]
type Strip=[material:string,rgb:number,points:Point[]]
// ngVqFz-l5hg 00:12–19, 00:52. Dedicated bridge panels, numbered
// from the Dangsan platform end. The river channel has no acoustic face.
// Each 5 m vertex is [top, inward return, cross tie height (0 if absent)].
export const dangsan=Array.from({length:1360/5+1},(_,i)=>{
  if(i<=220/5)return [1.63,0,0] // gPu-4oOsXZc 24:15–18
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
    }else if(face==='concrete'){
      strips.push(['cement',color,[[0,bottom,.82],[0,end,1]]])
    }else if(face==='fluted'){
      // Painted sheet with upright folds of nearly the same colour.
      strips.push(['paint',color,[[0,bottom,.86],[0,end,1]]])
      ribs.push([bottom,end,0,0])
    }else if(face==='bars'){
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
function curved(paint:number,glass:number,vertical=false){
  return section([[2.1,paint,vertical?'vertical':undefined],[3.19,glass,'glass'],
    [4.25,glass,'glass']],vertical?0x4a5966:0x596869,2,.32)
}
export const sections={
  bronze:withConduits(section([[3.66,0x958476,'vertical']],0xc1b7a9,2.5),.53),
  bronzeGlass:withConduits(section([[2.78,0x827469,'vertical'],[3.91,0xc0bab2,'glass'],
    [4.36,0x655c54]],0xb4afa7,2.5,.17),.53),
  cutting:section([[1.68,0x695f55,'vertical'],[2.62,0xaebabc,'glass'],[3.55,0xaebabc,'glass'],
    [3.86,0x655d52]],0x827c75,2.5,.18,.86),
  arch:section([[2.13,0x9e978e,'corrugated'],[3.18,0xb4beb9,'glass'],[6.42,0xaaa399,'corrugated']],0x8a8783,4),
  // Solid parapets of the Chowol viaduct (y1SC3C0GhiI 1122-1134, 1191-1194 s).
  bridgeWall:section([[2.2,0xe0e6ea,'concrete']],0xb9b3a5,10),
  // Plain precast panels outside the loops at Gonjiam (y1SC3C0GhiI 1398-1407 s).
  loopWall:section([[1.5,0xd6dfe5,'concrete']],0xbdbcb6,8,0,-.45),
  // Dense green net on the ground either side of Bubal (y1SC3C0GhiI 2274-2301,
  // 2376-2397 s). Close netting reads as a tinted sheet.
  greenNet:{...section([[1.95,0x9cc4ac,'glass']],0x86b8a0,3,0,.12),parapet:0xbdb8ac},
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
  // EverLine, RPyeaOIIqRE and Jt-wJk5vgaQ in opposite directions.
  parapetRib:onParapet([[3.05,0x7c8987,'fluted']],0x8b9795),
  // Fence on the ground beside a low kerb, its tips bent away from the track.
  fieldFence:onParapet([[1.71,0x94c97c,'mesh'],[2.11,0x94c97c,'mesh']],0x9bc988,-.42,.12),
  // Grey fence below the cut slope before Chodang, bent in at the top.
  slopeFence:onParapet([[2.35,0x82938a,'mesh'],[2.85,0x82938a,'mesh']],0x8d9b95,.34,.42),
  // Pale pickets on a low kerb beside the road at Gangnam University.
  picketFence:onParapet([[1.32,0xc6cbca,'bars']],0xbcc2c1,0,.34),
  parapetMesh:onParapet([[2.4,0x7fae68,'mesh']],0x84b56c),
  parapetClear:onParapet([[1.87,0x8f866f,'smoke']],0xaeb1ae),
  parapetPale:onParapet([[1.87,0xbcbfc0]],0xaeb1ae),
  foldedClear:onParapet([[1.87,0x8a7c5c,'smoke'],[3,0xf2efe6,'slats']],0xaeb1ae),
  foldedPale:onParapet([[1.87,0xbcbfc0],[3,0xf2efe6,'slats']],0xaeb1ae),
  topMesh:section([[2.24,0xa09b93],[3.5,0x65846d,'mesh']],0x70786f,3),
  skyGlass:section([[2.52,0x86b1c0,'glass'],[4.36,0x94c5d6,'glass'],[4.88,0x83aab5,'glass']],0x818d91,2.5,.3,.61),
  greyBands:section([[2.28,0xcacbc6],[2.49,0x868887],[4.4,0xc4c5c1]],0x898d8e,3),
  grey:section([[3.18,0xb8b6ac]]),
  sand:section([[4.15,0xc5af91]]),
  mint:section([[1.27,0x468d74],[1.91,0x98b8b2,'glass'],[3.5,0x6eaa54]]),
  glass:section([[1.91,0xb1b6b4],[3.18,0x7d9f9e,'glass']]),
  concrete:section([[2.21,0x999d9c,'cast']],0xc7c7bb,4),
  hood:section([[1.73,0xd5a135],[3.18,0x7d9f9e,'glass'],[4.7,0x7d9f9e,'glass'],[5.56,0x92abad,'glass']],0x656e68,3,.48),
  stripe:section([[1.23,0xc7b596],[2.25,0x2f6259],[4.4,0xc7b596]]),
  silver:curved(0xc1c2bc,0x96b9b4),
  hanyang:withConduits(section([[3.33,0xa6c2bf,'glass'],[4.32,0xa6c2bf,'glass']],0x596969,2,.31,2.27),.21),
  riverLow:section([[1.54,0x958e82,'vertical']],0x716e66,2.4),
  jamsillaru:withConduits(section([[4.17,0xc8cdcc,'corrugated']],0x9ca4a6,2),.72),
  teal:curved(0xc1c2bc,0x43bbbb),
  ivory:curved(0xd6d6c9,0xb9b5a0,true),
  blue:curved(0xd6d6c9,0x8da8b7,true),
  low:section([[1.75,0xc8cac4]],0x949894,2),
  lowSand:section([[1.76,0x9e9489,'vertical']],0x766d64,2),
  upright:section([[1.68,0x9eb9bf,'glass'],[2.86,0x9eb9bf,'glass'],[4,0x9eb9bf,'glass']],0x838c8e,2,0,.61),
  opaque:section([[3.25,0xd5d5c9,'vertical'],[4.15,0xd5d5c9,'vertical']],0x7e888c,2,.36),
  beige:section([[3.25,0xcabcaa,'vertical'],[4.15,0xcabcaa,'vertical']],0x847d72,2,.36),
  charcoal:section([[2.85,0x646664]],0x535558,2),
  rainbow:section([[1.56,0x72a8c8],[2.23,0xb3cd74],[3.37,0x94b6b3,'glass'],[3.75,0x699d6f]],0x6c8375,2.5,0,1),
  folded:section([[1.48,0x55805e],[2.36,0x769594,'glass'],[3.05,0xb8ce87,'vertical'],
    [3.7,0xa8c27e,'vertical']],0x62726a,2.5,.27),
  pale:section([[3.34,0xbace9d,'vertical'],[4.27,0xbace9d,'vertical']],0x71836c,2.5,.35),
  clear:section([[.94,0x83ac66,'vertical'],[1.9,0xa4b6b4,'glass'],[2.86,0xa4b6b4,'glass'],
    [3.82,0xa4b6b4,'glass'],[4.74,0xa4b6b4,'glass'],[4.96,0x799c67]],0x828d85,2.5),
  lowGlass:section([[.94,0x83ac66],[1.92,0xa4b6b4,'glass'],[2.9,0xa4b6b4,'glass']],0x59705e,2.5),
  lime:section([[1,0x89afbe,'vertical'],[1.87,0x84a579,'vertical'],[2.76,0xbaca9f,'vertical'],
    [3.38,0xabbcb6,'vertical'],[4.3,0xb9ca8d,'vertical']],0x889488,2.5),
  pastel:section([[1.1,0x95bcca],[1.93,0xbaca8e],[2.76,0xd1d8c1],[3.55,0x75a880]],0x718076,2.5,.29),
  meadow:section([[1.74,0x97bf78,'vertical'],[2.65,0xabc3b7,'glass'],[3.56,0xabc3b7,'glass'],[3.87,0x9abd76]],0x658069,2.5),
  mosaic:section([[1.64,0x85aa70],[2.51,0xc9c7a4],[4.15,0x8fbfc5]],0x50585b,2),
  mesh:section([[2.3,0x899192,'mesh']],0x666f72,2.5),
  greenMesh:section([[2.3,0x588369,'mesh']],0x466750,2.5)
}
type Style=keyof typeof sections
export type NoiseRow=[route:string,from:string,to:string,start:number,end:number,side:-1|0|1,style:Style]
export type NoiseRun={first:number,last:number,side:number,style:Style}
const surveyed=[...east,...west,...gyeongchun,...cab]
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
  const cuts=c.track?spans(c).map(({a,b})=>[a,b]):[]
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
