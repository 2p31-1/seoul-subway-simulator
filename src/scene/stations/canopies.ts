import type {Platform} from '../../course.ts'
import {HALF,type Batch,type ProfilePoint} from '../geometry.ts'
import {gapAt,sidingAt} from '../way.ts'
import {kiosk} from './sangbong.ts'
import {deckReach} from './bridge-hall.ts'
import {croftBay,croftHall,undercroft} from './undercroft.ts'
import {supports,suspension} from '../catenary.ts'
import {platformEnd} from '../turnout.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'

type Apron={left:number,right:number}
// Distances from the centre line between the two middle tracks: the edge of
// the platform facing it, the far edge, and the row of columns.
type Edge={near:number,far:number,post:number}
type Roof={
  // Soffit of the generic fittings: lights, signs and column shafts stop here.
  h:number
  shape:(e:Edge)=>ProfilePoint[]
  rib:'beam'|'truss'|'tube'
  // The contact line hangs from the roof instead of a separate portal.
  hung?:boolean
  // One pane per bay: first segment of the profile, length along the track
  // and, where the strip crosses the whole slope, the last segment.
  sky?:[number,number,number?]
  skin?:number
  // Continuous panel over the tracks between the two halves of the roof.
  crown?:number
  // Paint of the edge over the tracks, where it differs from the gutter.
  rim?:number
  wall?:number
  windows?:boolean
  // Every frame carries on across the opening over the tracks.
  tie?:boolean
  arches?:boolean
  forks?:boolean
  // A colour here sets the casing apart from the post above it.
  cladding?:boolean|number
  // Dark pipes bundled round the post above the casing.
  pipes?:number
  // Dark square stone set in the floor round each column.
  mat?:number
  booth?:number
  // Depth of the pipe lattice between the columns, along and across.
  girder?:number
  // Square stone under the foot of each column.
  block?:number
  // Drink machines on the platform.
  machines?:boolean|'red'|'amber'|number[]
  // Columns stand in the outside wall and leave the platform clear.
  wallPosts?:boolean
  // Lamp posts that end below the roof, and a blue rail along the wall.
  mast?:boolean
  // One segment of the profile lined with flat panels: index and colour.
  soffit?:[number,number]
  // Pairs of wide clad cylinders lean in from the outside wall.
  raking?:boolean
  // Raking struts from each column to both edges.
  limbs?:boolean
  // Height above the platform where the struts leave the column.
  foot?:number
  // The column passes from its own colour to the frame colour at the roof.
  cap?:boolean
  // Lower part of each column, up to 1.42 m.
  skirt?:number
  // Flared cone around the foot of a round column.
  cone?:number
  // Radius of the round columns, where it differs from .19 m.
  shaft?:number
  // Mirror-finished stainless cladding.
  polished?:boolean
  // Four tubes tied by diagonals replace the single column.
  lattice?:boolean
  // Four stainless tubes rise from a clad square foot.
  tubes?:boolean
  // Two tubes tied by rungs on a stone foot, side by side across the platform.
  twin?:boolean
  // Two rows of columns outside the stair bays, or their distance from the
  // middle. Beyond 1.3 m the island carries them past the stairs.
  pair?:boolean|number
  // Segments of the profile glazed from end to end.
  clear?:number[]
  // Leading segments left open to the sky between the ribs.
  open?:number
  // Undulating edge boards.
  wave?:number
  tint?:number
  // Louvred screen outside the loop tracks.
  screen?:number
  // Glazed windbreak outside the loop tracks, curving in at the top.
  windbreak?:number
}

// An arch between the two column rows with flat wings outside them.
const nave=(y:number)=>({near,far,post}:Edge):ProfilePoint[]=>
  [[near-.6,5.22+y],[post-2.1,5.42+y],[post-1.7,5.95+y],[post-1.1,6.32+y],[post,6.5+y],[post+1.1,6.32+y],[post+1.7,5.95+y],[post+2.1,5.42+y],[far+.6,5.22+y]]
const barrel=(eave:number,rise:number,over=.45)=>({near,far}:Edge):ProfilePoint[]=>
  Array.from({length:9},(_,i)=>{
    const t=i/8
    return [near-over+(far-near+2*over)*t,eave+rise*(1-(2*t-1)**2)]
  })
const bent=(near:number,middle:number,far:number,over=.45)=>(e:Edge):ProfilePoint[]=>
  [[e.near-over,near],[(e.near+e.post)/2,(near+middle)/2],[e.post,middle],[(e.far+e.post)/2,(far+middle)/2],[e.far+over,far]]
const vaulted=(slit:number,ridge:number,eave:number,over:number,power:number)=>({far}:Edge):ProfilePoint[]=>
  Array.from({length:9},(_,i)=>{
    const t=i/8
    return [slit+(far+over-slit)*t,ridge-(ridge-eave)*t**power]
  })

// Roof sections read from platform photographs of each station
// (docs/seoul-station-survey.md). Heights above the rail are estimates made
// against the 1.65 m doors and the platform width.
const gyeongchun:Record<string,Roof>={
  K120:{h:5.3,shape:barrel(5.35,1.25,.5),rib:'beam',pair:2.85,skirt:0x94806a,booth:0x1f66a8},
  P124:{machines:'amber',h:5.35,shape:vaulted(1.25,8.15,5.72,.1,1),rib:'beam',hung:true,rim:0x4fa184,tubes:true,sky:[5,2.4],wall:5.68,booth:0x2c4f7c},
  P125:{shaft:.27,machines:true,h:5.55,shape:({far})=>vaulted(1.9,8.3,5.7,3.75,1.8)({near:0,far,post:0}),rib:'tube',pair:1.6,hung:true,tie:true,windows:true,block:0xbab5aa,booth:0x9db4b0},
  P126:{machines:true,h:5.05,shape:bent(5.82,5.16,5.82,.5),rib:'beam',booth:0xa3b9b0},
  P127:{h:5.4,shape:vaulted(.95,8.3,5.74,.12,2.1),rib:'truss',hung:true,wall:5.7,mast:true,tubes:true},
  P128:{shaft:.3,machines:'red',h:5.55,shape:({far})=>vaulted(1.35,8.35,6.95,3.75,1.8)({near:0,far,post:0}),rib:'beam',hung:true,sky:[1,1.35,7],windows:true,tie:true,booth:0x86b7a8},
  P130:{machines:'amber',h:5,shape:barrel(5.02,1.02,.55),rib:'truss',twin:true,booth:0x5fa39f},
  P131:{shaft:.24,h:4.95,shape:barrel(4.98,1,.55),rib:'beam',booth:0x9fb3b4},
  P132:{machines:'amber',h:5,shape:bent(5.68,5.1,5.68,.7),rib:'beam',booth:0x8fb0bb,lattice:true},
  P133:{h:4.98,shape:barrel(5.02,.72,.4),rib:'beam',skirt:0x4f9ea2,booth:0x2f5f95},
  P134:{machines:'red',h:5.3,shape:({near,far,post})=>[[.62,7.12],[near-2.1,7.06],[near,6.86],[(near+post)/2,6.6],[post,6.28],[(far+post)/2,5.92],[far-.35,5.56],[far+.25,5.2],[far+.42,4.86]],rib:'beam',hung:true,tie:true,booth:0x55b3ae},
  P135:{h:4.95,shape:barrel(5,1.05,.35),rib:'beam',wall:4.98,wallPosts:true},
  P136:{shaft:.28,machines:true,h:5.5,shape:vaulted(0,7.75,5.75,.75,2.2),rib:'truss',hung:true,forks:true,booth:0x2f5f95},
  P137:{shaft:.24,machines:'red',h:5.5,shape:({near,far,post})=>[[1.15,7.5],[near-2.5,7.32],[near,6.98],[(near+post)/2,6.72],[post,6.42],[(far+post)/2,6.3],[far+.1,6.2]],rib:'tube',hung:true,sky:[0,2.2],arches:true,booth:0x3f8d70},
  P138:{shaft:.24,h:4.95,shape:bent(5.02,6,5.02,.75),rib:'beam',booth:0x33517c},
  P139:{machines:'red',booth:0x4f8a7f,h:5.75,shape:vaulted(1.1,8.35,6.35,.1,1),rib:'beam',hung:true,crown:0x7c9c4c,wall:6.3,cladding:true},
  P140:{shaft:.28,machines:'red',h:5,shape:barrel(5.04,1.1,.5),rib:'beam',booth:0x7fae95}
}
// Jungang Line from Dosim to Jipyeong, same reading.
const jungang:Record<string,Roof>={
  K127:{machines:[0xaeb1bb,0xaeb1bb],h:5.7,shape:({far})=>[[.95,7.95],[3.9,7.75],[far-3.2,7.2],[far-1.7,5.75],[far+.1,6.15]],rib:'beam',hung:true,crown:0x9c8f7e,sky:[0,5.4],clear:[4],soffit:[3,0xdcc9ae],wall:6.1,wallPosts:true,raking:true},
  K128:{h:5,shape:barrel(5.05,1.12,.6),rib:'truss',sky:[5,2.6],booth:0xb4c6c4},
  K129:{machines:[0xc3c6c7],h:5.35,shape:bent(6.02,5.6,6.02,.8),rib:'beam',sky:[0,2.4],limbs:true,pair:.78,windbreak:0x7fb79c},
  K130:{machines:true,h:4.98,shape:barrel(5.02,.95,.6),rib:'beam',booth:0x24508e},
  K131:{h:4.98,shape:barrel(5.02,.9,.6),rib:'beam'},
  K132:{machines:true,h:4.98,shape:barrel(5.02,.72,.6),rib:'beam'},
  K133:{h:4.98,shape:barrel(5.02,.82,.6),rib:'beam'},
  K134:{h:4.92,shape:({near,far})=>[[near-.45,5.72],[(near+far)/2,5.36],[far+.1,4.98]],rib:'beam',wall:4.95,wallPosts:true},
  K135:{machines:true,h:4.98,shape:barrel(5.04,1,.7),rib:'beam',booth:0xb9c6c6},
  K136:{h:4.98,shape:barrel(5.02,.86,.6),rib:'beam',booth:0x2a5f9e},
  K137:{h:4.98,shape:barrel(5.04,1,.6),rib:'beam'},
  K138:{booth:0xb9c6c6,h:4.98,shape:barrel(5.02,.9,.6),rib:'beam',cone:0x9b9da8}
}
// Gyeongui Line from Munsan to Goksan. The Seohae Line calls at the last
// four and shares their platforms.
const gyeongui:Record<string,Roof>={
  K335:{machines:true,booth:0xb9c6c6,h:5.05,shape:nave(-.22),rib:'beam',pair:true,cap:true,cladding:true},
  K334:{machines:[0xb3202a,0xe6e2cf],h:5.05,shape:barrel(5.08,.62,.7),rib:'beam',cladding:true},
  K333:{machines:true,h:5.25,shape:({near,far,post})=>[[near-.7,5.62],[near+1.5,5.54],[post,5.46],[far-1.5,5.54],[far+.7,5.62]],rib:'beam',sky:[1,3.2],tint:0x9cc4ba,cladding:true,pipes:0x3d3835},
  K331:{machines:[0xbfc3c6,0xd08a30],h:5.35,shape:({near,far,post})=>[[0,8.05],[near*.42,7.88],[near*.8,7.38],[near+.55,6.5],[post,5.95],[far+.35,5.42]],rib:'beam',hung:true,clear:[1,2,3],screen:0x7f9bb0,cladding:0xd3c4b0},
  K330:{machines:true,h:5.25,shape:bent(6,5.45,6,.7),rib:'beam',limbs:true},
  K329:{machines:true,h:5.15,shape:bent(5.24,5.86,5.24,.6),rib:'beam'},
  K328:{mat:0x45484b,machines:[0xe0b21e,0x8e9396],h:5.05,shape:bent(5.95,5.2,5.95,.6),rib:'beam'},
  K327:{machines:[0xe6e2bf,0xc3c6c7],h:5.05,shape:bent(5.12,5.88,5.12,.6),rib:'truss',clear:[2,3],tint:0x23a07c,cladding:0xd4d6d0},
  K326:{machines:true,h:4.98,shape:barrel(5.02,1.02,.6),rib:'beam',pair:true,cladding:true},
  K325:{h:4.98,shape:barrel(5.02,1.12,.6),rib:'beam',sky:[6,2.8],booth:0x9fb8b4},
  K324:{machines:[0xc3c6c7,0x9fa3ab],h:5.1,shape:bent(5.92,5.26,5.92,.6),rib:'beam',cladding:true,booth:0x9cc0ba},
  K323:{h:5.1,shape:bent(5.72,5.24,5.72,.6),rib:'beam'},
  // An arch between the two rows of columns, flat wings outside them (355).
  K322:{booth:0x9fb0b4,machines:true,h:5.3,shape:nave(0),rib:'beam',pair:true,cladding:true},
  K321:{h:5.1,shape:bent(5.98,5.24,5.98,.6),rib:'beam',sky:[0,2.6],tint:0xe2e3d2},
  K320:{booth:0xa8b4b6,h:5.1,shape:bent(5.76,5.3,5.76,.6),rib:'beam',cladding:true},
  K319:{machines:[0x8d9396,0x8d9396],h:5.25,shape:bent(5.95,5.5,5.95,.6),rib:'truss',pair:true,girder:.95,booth:0x9fb0b4},
  K318:{h:4.98,shape:barrel(5.04,.72,.6),rib:'beam',cladding:true,booth:0x93a4a8},
  K317:{h:5.35,shape:bent(5.62,6.05,5.62,.7),rib:'beam',limbs:true,foot:.1,pair:1.5,sky:[1,4.2],tint:0x4db4d8,wave:0x8dd3f4,booth:0x2a6fae},
  K316:{machines:true,h:5.05,shape:bent(5.2,5.62,5.2,.7),rib:'beam',limbs:true,cladding:true}
}
// The Seoul Station branch leaves Gajwa from a separate surface platform.
const branch:Record<string,Roof>={
  K315:{h:4.95,shape:barrel(5,.85,.6),rib:'beam'}
}
// Hoegi to Deokso. At Jungnang, Guri and Yangjeong one arch spans all four
// tracks. The Gyeongchun Line uses the platforms from Hoegi to Mangu.
const namyangju:Record<string,Roof>={
  K118:{h:5.05,shape:barrel(5.1,1.2,.6),rib:'beam',pair:true,cap:true,cladding:true},
  K119:{h:5.35,shape:vaulted(0,8.5,5.45,.1,1.8),rib:'beam',hung:true,clear:[1,2],wall:5.43,wallPosts:true},
  K120:{h:5,shape:barrel(5.05,.95,.6),rib:'beam'},
  K121:{machines:true,h:4.98,shape:barrel(5.04,.95,.6),rib:'beam'},
  K122:{machines:true,h:5.05,shape:bent(5.62,5.22,5.62,.6),rib:'beam',polished:true,booth:0xb9c6c6},
  K123:{machines:[0xc9cccd,0xdad9d4],booth:0x5c8f7c,h:5.3,shape:vaulted(0,8.45,5.42,.1,1.8),rib:'beam',hung:true,clear:[2,3,4],wall:5.4,wallPosts:true},
  K124:{machines:true,h:5.05,shape:barrel(5.08,1.15,.6),rib:'beam'},
  K125:{machines:true,h:5.2,shape:vaulted(0,8.2,5.32,.1,1.8),rib:'beam',hung:true,open:4,wall:5.3,wallPosts:true,booth:0x2b4f86},
  K126:{machines:true,h:5.1,shape:({near,far,post})=>[[near-.6,5.98],[(near+post)/2-.2,5.8],[post-.65,5.32],[post+.65,5.32],[(far+post)/2+.2,5.8],[far+.6,5.98]],rib:'beam',clear:[1,2,4,5],tint:0x0a704f,cladding:true}
}
const shared:Record<string,string>={S07:'K326',S08:'K325',S09:'K324',S10:'K323'}
export const stationRoof=(route:string,id:string)=>
  route.startsWith('Kf')?gyeongchun[id]??namyangju[id]:route==='KcS'&&branch[id]?branch[id]:route.startsWith('Kc')?jungang[id]??gyeongui[id]??namyangju[id]:route.startsWith('Ki')?gyeongui[shared[id]]:undefined

// Shared with the column rows in openStation.
export const pairOf=(row:{pair?:boolean|number})=>typeof row.pair==='number'?row.pair:1.96

function level(line:ProfilePoint[],q:number){
  for(let i=1;i<line.length;i++){
    const [u,y]=line[i-1],[v,h]=line[i]
    if(q<=v)return y+(h-y)*Math.max(0,(q-u)/(v-u))
  }
  return line[line.length-1][1]
}

// Ceiling colours are sampled from photographs, where the underside is lit by
// the ballast and the platform. The scene has no such bounce, so raise them.
// Brightening also deepens the warm cast of the samples, so halve that.
export const lift=(color:number)=>{
  const mean=((color>>16&255)+(color>>8&255)+(color&255))/3
  return [16,8,0].reduce((sum,k)=>sum|Math.min(0xe6,Math.round(((color>>k&255)+mean)*.85))<<k,0)
}

/** Blue name strip on a column, on the side `o` of it. Slim round shafts carry
 * it bent, the others flat on a shallow back. */
export function nameStrip(b:Batch,key:string,d:number,x:number,y:number,reach:number,o:number,along=false,bent=false){
  const face=along?(o<0?0:Math.PI):o*HALF
  if(bent)return b.wrap(key,d,x,y,reach+.006,1.1,face)
  const t=along?o:0,k=along?0:o
  b.box('paint',d+t*reach,x+k*reach,y,along?.33:.045,1.1,along?.045:.33,0x1a4aa5)
  b.face(key,d+t*(reach+.026),x+k*(reach+.026),y,.33,1.1,face)
}

/** Four stainless tubes on a clad square foot, with floodlights on the ones
 * that end below the roof. */
export function tubePost(b:Batch,d:number,x:number,f:number,top:number,lamps=false){
  for(const k of [-.13,.13])for(const t of [-.13,.13])
    b.pole('chrome',d+t,x+k,(f+1.5+top)/2,.045,top-f-1.5,0xc9cccb)
  b.box('steel',d,x,f+.78,.42,1.56,.42,0xb4b7b5)
  b.box('rubber',d,x,f+.05,.44,.1,.44,0x2c2f31)
  if(lamps)for(const t of [-1,1])b.box('steel',d+t*.3,x,top+.06,.44,.1,.3,0xdadddb)
}

// `cut` is the bay left open where a stair climbs to a concourse overhead.
export function canopies(b:Batch,st:Platform,aprons:Apron[],a:number,z:number,f:number,access:number,cut:boolean,name?:string){
  const c=b.course,row=stationRoof(c.line.code,st.stop.code)!
  const common=stationSurvey(c.line.code,st.stop.code),gap=gapAt(c,st.d)
  // From the middle to the outermost track.
  const outer=gap/2-Math.min(0,sidingAt(c,st.d))
  const centre=(d:number)=>gapAt(c,d)/2
  const bays=Math.ceil((z-a)/7.3),pitch=(z-a)/bays
  const croft=undercroft(c,st),clear=croft||6
  const spans=cut?[[a,access-clear],[access+clear,z]]:[[a,z]]
  if(croft){
    if(!deckReach(c,st))croftHall(b,st,access,Math.min(...aprons.map(p=>p.left)),Math.max(...aprons.map(p=>p.right)),croft)
    for(const {left,right} of aprons)for(const s of [-1,1]){
      const ends=[access+s*6.1,access+s*croft].sort((p,q)=>p-q)
      croftBay(b,st,ends[0],ends[1],left,right,f)
    }
  }
  for(const {left,right} of aprons){
    const mid=(left+right)/2,s=mid>=gap/2-.01?1:-1
    // A lone island lies across the centre line.
    const lone=left<gap/2&&right>gap/2
    const near=lone?left-gap/2:Math.min(Math.abs(left-gap/2),Math.abs(right-gap/2)),far=Math.max(Math.abs(left-gap/2),Math.abs(right-gap/2))
    const post=(near+far)/2,line=row.shape({near,far,post})
    const active=left<=st.edge+.05&&right>=-st.edge-.05
    const survey={...common,...platformDetails(c.line.code,st.stop.code,active?c.dir:-c.dir)}
    const paint=survey.beam??0x8e9592,ceiling=lift(survey.ceiling??0x77736c),skin=row.skin??0x9aa19f
    const at=(d:number,q:number,y:number)=>b.coord(d,centre(d)+s*q,y)
    const strip=(u:number,v:number,i:number,glass:boolean)=>{
      const top:ProfilePoint[]=[line[i-1],line[i]].map(([q,y])=>[s*q,y] as ProfilePoint)
      if(glass)return b.sweep(row.tint===undefined?'glass':'dangsan-skylight',u,v,top,row.tint??0xdfe7e4,1,3.2,centre,row.tint===undefined?undefined:()=>3.4)
      b.sweep('base',u,v,top,skin,2,3.2,centre)
      if(row.soffit?.[0]===i)return b.sweep('base',u,v,top.map(([q,y])=>[q,y-.06] as ProfilePoint),row.soffit[1],2,3.2,centre,()=>1.5)
      b.sweep('roof-deck',u,v,top.map(([q,y])=>[q,y-.06] as ProfilePoint),ceiling,.8,3.2,centre,()=>1.5)
    }
    for(const [u,v] of spans){
      const open=row.open??0
      for(let i=1+open;i<line.length;i++){
        if(!row.sky||i-1<row.sky[0]||i-1>(row.sky[2]??row.sky[0])){strip(u,v,i,row.clear?.includes(i)??false);continue}
        const n=Math.ceil((v-u)/pitch),step=(v-u)/n,l=row.sky[1]/2
        for(let j=0;j<n;j++){
          const d=u+(j+.5)*step
          strip(u+j*step,d-l,i,false);strip(d-l,d+l,i,true);strip(d+l,u+(j+1)*step,i,false)
        }
      }
      for(let i=Math.max(1,open);i<line.length-1;i++){
        const [q,y]=line[i]
        b.sweep('paint',u,v,[[s*q-.035,y-.07],[s*q-.035,y-.17],[s*q+.035,y-.17],[s*q+.035,y-.07]],paint,1,3.2,centre)
      }
      // Rolled edges. The far one carries the rain gutter.
      for(const [q,y] of line[0][0]?[line[0],line[line.length-1]]:[line[line.length-1]])
        b.sweep('paint',u,v,[[s*q-.05,y+.07],[s*q-.05,y-.23],[s*q+.05,y-.23],[s*q+.05,y+.07]],q===line[0][0]?row.rim??survey.fascia??paint:survey.fascia??paint,1,3.2,centre)
      if(row.rim!==undefined&&line[0][0]){
        // The opening over the tracks is lined with deep boards and tied
        // across once per frame.
        const [q,y]=line[0]
        b.sweep('paint',u,v,[[s*q-.03,y+.05],[s*q-.03,y-.5],[s*q+.03,y-.5],[s*q+.03,y+.05]],row.rim,1,3.2,centre)
      }
      if(row.wave!==undefined)for(const [q,y] of [line[0],line[line.length-1]]){
        // Susaek: a light blue board rises and dips along both eaves.
        const count=Math.ceil((v-u)/1.7),step=(v-u)/count,crest=(d:number)=>y+.42+.36*Math.sin((d-a)*2*Math.PI/15.3)
        for(let j=0;j<count;j++){
          const d=u+j*step,e=d+step
          for(const [m,n] of [[d,e],[e,d]])b.quad('paint',at(m,q,crest(m)-.62),at(n,q,crest(n)-.62),at(n,q,crest(n)),at(m,q,crest(m)),row.wave)
        }
      }
      if(row.crown!==undefined&&s>0){
        const q=line[0][0],y=line[0][1],n=Math.ceil((v-u)/pitch),step=(v-u)/n
        for(let j=0;j<n;j++){
          const d=u+j*step
          b.sweep('base',d,d+step*.8,[[-q,y],[0,y+.12],[q,y]],row.crown,2,3.2,centre)
          b.sweep('glass',d+step*.8,d+step,[[-q,y],[0,y+.12],[q,y]],0xe6ece8,1,3.2,centre)
        }
      }
    }
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*pitch
      if(cut&&Math.abs(d-access)<clear+.1)continue
      const drop=.16,r=row.rib==='tube'?.075:.07
      for(let j=1;j<line.length;j++){
        if(row.soffit?.[0]===j)continue
        const [u,y]=line[j-1],[v,h]=line[j]
        if(row.rib==='tube')b.rod('paint',at(d,u,y-drop-.1),at(d,v,h-drop-.1),r,paint)
        else b.rod('paint',at(d,u,y-drop),at(d,v,h-drop),r,paint,row.rib==='truss'?.1:.24)
        if(row.rib!=='truss')continue
        const low=(k:number)=>line[k][1]-drop-(row.girder??.52)*Math.sin(Math.PI*(.12+.76*k/(line.length-1)))
        b.rod('paint',at(d,u,low(j-1)),at(d,v,low(j)),.05,paint,.09)
        b.rod('paint',at(d,j%2?u:v,j%2?y-drop:h-drop),at(d,j%2?v:u,low(j%2?j:j-1)),.032,paint,.06)
      }
      if(row.tie&&s>0){
        const [q,y]=line[0]
        b.rod('paint',at(d,-q,y-drop),at(d,q,y-drop),r,paint,.2)
      }
      const stair=!(typeof row.pair==='number'&&row.pair>1.3)&&Math.abs(d-access)<11,x=centre(d)+s*post
      if(row.raking)for(const o of [-.8,.8]){
        // Dosim, photographs 23136, 4535, 33560 and 34988.
        const foot=far-1.5,head=far-2.4,top=level(line,head)-.05,color=survey.postColor??paint
        const p=(t:number)=>at(d+o,foot+(head-foot)*t,f+(top-f)*t)
        b.rod('paint',p(0),p(1),.35,color)
        for(const t of [.36,.68])b.rod('paint',p(t-.004),p(t+.004),.362,0x8d9193)
        b.box('base',d+o,centre(d+o)+s*(foot-.04),f+.3,.92,.6,.92,0xb3aea6)
      }
      // Rooms and machines share the column row; where the columns stand in the
      // wall they back onto it (#36221, #37831, #38017).
      const mid=d+pitch/2,row0=centre(mid)+s*post,back=(q:number)=>row.wallPosts?centre(mid)+s*(far-q):row0
      if(row.booth!==undefined&&(i===5||i===bays-6)&&Math.abs(mid-access)>11)
        waitingRoom(b,mid,back(1.12),f,row.booth)
      if(row.machines&&i===bays-7&&Math.abs(mid-access)>11)
        if(typeof row.machines==='string')kiosk(b,mid,row0,f,row.machines==='amber')
        else{
          const paint=Array.isArray(row.machines)?row.machines:[0xb9bec1,0xe0dcae]
          vendors(b,mid,back(.62),f,-s,paint.length,paint)
        }
      if(row.wallPosts)continue
      if(stair)b.box('paint',d,x,row.h,3.2,.2,.22,paint)
      // At Yadang and Mangu square panels box in the columns beside the
      // stairs (27756, 33098, 6001, 19369).
      if(stair&&(st.stop.code==='K328'||st.stop.code==='K121'))for(const o of [-1.41,1.41]){
        b.box('base',d,x+s*o,(f+row.h)/2,.56,row.h-f,.8,0xdfe3df)
        for(const y of [1.2,2.4,3.6])b.box('steel',d,x+s*o,f+y,.564,.016,.804,0x8a8f8c)
        b.box('base',d,x+s*o,f+.05,.58,.1,.82,0x3f4245)
      }
      // The clad columns also flank the stairs (Daegok 355, Munsan 24713).
      if(stair&&row.cladding)for(const o of [-1.41,1.41]){
        b.pole('base',d,x+s*o,f+1.45,.3,2.9,typeof row.cladding==='number'?row.cladding:survey.postColor??0xded6c9)
        b.pole('steel',d,x+s*o,f+1.46,.304,.018,0x8a8781)
        const bare=row.cap?paint:row.pipes
        if(bare!==undefined)b.box('paint',d,x+s*o,(f+2.9+row.h)/2,.42,row.h-f-2.9,.42,bare)
        b.pole('base',d,x+s*o,f+.05,.32,.1,0x8f8c86)
      }
      for(const o of row.pair&&!stair?[-pairOf(row),pairOf(row)]:[0]){
        const top=level(line,post+o)-.2
        if(top>row.h&&!(row.mast&&!stair))b.box('paint',d,x+s*o,(row.h+top)/2,.2,top-row.h,.22,row.cap?paint:survey.postColor??paint)
        // Munsan and Hoegi (3172): the green shaft shows above the white casing.
        if(row.cap&&!stair)b.box('paint',d,x+s*o,(f+2.9+row.h)/2,.46,row.h-f-2.9,.46,paint)
        if(row.pipes!==undefined&&!stair)b.box('paint',d,x+s*o,(f+2.9+row.h)/2,.44,row.h-f-2.9,.44,row.pipes)
        if(row.mat!==undefined&&!stair)b.box('base',d,x+s*o,f+.007,1.25,.014,1.25,row.mat)
        if(row.cladding&&!stair){
          const stone=typeof row.cladding==='number'?row.cladding:survey.postColor??0xc0bec1
          b.pole('base',d,x+s*o,f+1.45,.37,2.9,stone)
          // Two courses of slabs meet at chest height above a low foot
          // (#4236 Daegok, #1053 Tanhyeon).
          b.pole('steel',d,x+s*o,f+1.46,.374,.018,0x8a8781)
          b.pole('base',d,x+s*o,f+.05,.395,.1,0x8f8c86)
        }
      }
      if(row.skirt!==undefined)for(const o of stair?[-1.41,1.41]:row.pair?[-pairOf(row),pairOf(row)]:[0])
        b.pole('paint',d,x+s*o,f+.71,.2,1.42,row.skirt)
      if(row.girder!==undefined&&!stair){
        // Gangmae, photographs 357 and 25245: heavy pipes lean out from the
        // columns to both edges, with a lattice girder over each row.
        const top=(q:number)=>level(line,post+q)-drop
        for(const o of [-pairOf(row),pairOf(row)]){
          const low=(e:number)=>at(e,o,top(o)-row.girder!),high=(e:number)=>at(e,o,top(o)-.06)
          const run=i<bays-1&&!(cut&&Math.abs(d+pitch-access)<clear+.1)?pitch:0
          if(run){
            b.rod('paint',low(d),low(d+run),.08,paint)
            for(let j=0;j<4;j++)b.rod('paint',(j%2?low:high)(d+run*j/4),(j%2?high:low)(d+run*(j+1)/4),.05,paint)
            // Pipes fan out from the girder to a chord under the eaves, and
            // cross the middle between the two girders.
            const k=Math.sign(o),edge=Math.min(Math.abs(far-post),Math.abs(near-post))-.7
            const eave=(e:number)=>at(e,k*edge,top(k*edge)-.16)
            b.rod('paint',eave(d),eave(d+run),.05,paint)
            for(let j=0;j<2;j++){
              b.rod('paint',low(d+run*(j+.5)/2),eave(d+run*j/2),.045,paint)
              b.rod('paint',low(d+run*(j+.5)/2),eave(d+run*(j+1)/2),.045,paint)
            }
            if(o>0)for(const j of [0,.5]){
              const other=(e:number)=>at(e,-o,top(-o)-row.girder!)
              b.rod('paint',low(d+run*j),other(d+run*(j+.5)),.045,paint)
              b.rod('paint',low(d+run*(j+.5)),other(d+run*j),.045,paint)
            }
          }
          const k=Math.sign(o),end=Math.min(Math.abs(far-post),Math.abs(near-post))-.4
          b.rod('paint',at(d,o,f+2.95),at(d,k*end,top(k*end)-.05),.085,paint)
        }
      }
      // Toegyewon, photograph 25733.
      if(row.block!==undefined)for(const o of row.pair&&!stair?[-pairOf(row),pairOf(row)]:[0])
        b.box('base',d,x+s*o,f+.16,.62,.32,.62,row.block)
      if(row.cone!==undefined&&!stair){
        // Jipyeong, photograph 6006.
        const ring=(i:number,r:number,y:number)=>b.coord(d+Math.cos(i*Math.PI/6)*r,x+Math.sin(i*Math.PI/6)*r,f+y)
        for(let i=0;i<12;i++)b.quad('paint',ring(i,.39,0),ring(i+1,.39,0),ring(i+1,.2,.36),ring(i,.2,.36),row.cone)
      }
      if(st.stop.code==='P134'&&!stair){
        b.pole('paint',d,x,f+2.74,.36,.34,0x4f9fa8)
        b.pole('paint',d,x,f+1.22,.27,2.44,0xd5d8d6)
      }
      if(row.rim!==undefined&&s>0)b.box('paint',d,centre(d),line[0][1]-.2,2*line[0][0],.14,.12,row.rim)
      if(row.tubes&&!stair){
        // Those of Geumgok end below the roof (567, 5325, 33412).
        if(row.mast)tubePost(b,d,x,f,f+4.1,true)
        else tubePost(b,d,x,f,row.h)
      }
      if(row.lattice&&!stair){
        // Blue to shoulder height at Cheongpyeong.
        for(const k of [-1,1])for(const t of [-1,1]){
          b.pole('paint',d+t*.42,x+k*.42,(f+row.h)/2,.085,row.h-f,survey.postColor??paint)
          b.pole('paint',d+t*.42,x+k*.42,f+1.05,.092,2.1,0x3a88c4)
          // Each tube stands on its own stone (37256).
          b.box('base',d+t*.42,x+k*.42,f+.09,.44,.18,.44,0xaaa7a0)
        }
        for(const y of [2.2,3.1])for(const k of [-1,1]){
          b.rod('paint',b.coord(d-.42,x+k*.42,f+y),b.coord(d+.42,x+k*.42,f+y+.75),.04,paint,.07)
          b.rod('paint',b.coord(d+k*.42,x-.42,f+y),b.coord(d+k*.42,x+.42,f+y+.75),.04,paint,.07)
        }
      }
      // Name strips of Maseok (#33956), Cheongpyeong (#33408), Geumgok (#33412)
      // and Byeollae (#33205), whose columns are not plain shafts.
      if(name&&!stair)for(const k of [-1,1]){
        if(row.twin)nameStrip(b,name,d,x+k*.33,f+2.1,.15,k,false,true)
        else if(row.lattice)nameStrip(b,name,d,x+k*.42,f+2.55,.11,k)
        else if(row.mast||row.tubes)nameStrip(b,name,d,x,f+2.2,.2,k)
      }
      if(row.twin&&!stair){
        const color=survey.postColor??paint
        b.box('base',d,x,f+.17,1.16,.34,.62,0xb7b5b0)
        for(const k of [-.33,.33])b.pole('paint',d,x+k,(f+.34+row.h)/2,.15,row.h-f-.34,color)
        for(let y=1.05;y<row.h-f-.4;y+=.95)b.box('paint',d,x,f+y,.4,.2,.2,color)
      }
      if(!stair&&!row.pair&&!row.limbs&&!row.forks&&!row.lattice&&!row.tubes)for(const k of [-1,1])
        b.rod('paint',b.coord(d,x,row.h-.62),at(d,post+k*1.36,level(line,post+k*1.36)-.26),.065,paint,.12)
      if(row.limbs&&!stair)for(const k of [-1,1]){
        const reach=(far-near)/2-.5,q=post+k*reach,foot=f+(row.foot??2.35),color=survey.postColor??paint
        if(row.foot!==undefined){
          // Susaek: two rows of straight tubes, each with bent ones opening
          // from the floor along the platform and out over the track
          // (photographs 26732, 33679 and 23566).
          const from=k*(row.pair?pairOf(row):0),out=k*reach-from
          const bend=(t:number)=>[t**2.1,foot+(level(line,q)-.3-foot)*t]
          for(let j=0;j<3;j++){
            const [u,y]=bend(j/3),[v,h]=bend((j+1)/3)
            b.rod('paint',at(d,post+from+out*u,y),at(d,post+from+out*v,h),.13,color)
            for(const e of [-1,1])b.rod('paint',at(d+e*2.1*u,post+from,y),at(d+e*2.1*v,post+from,h),.12,color)
          }
          continue
        }
        // Ungilsan: the struts start from twin columns tied by a beam.
        const twin=typeof row.pair==='number'?k*row.pair:0
        if(twin&&k>0)b.box('paint',d,x,foot+.3,2*twin+.5,.22,.26,color)
        b.rod('paint',at(d,post+twin,foot),at(d,q,level(line,q)-.3),.13,color)
        b.rod('paint',at(d,post+twin+(k*reach-twin)*.5,foot+(level(line,q)-.3-foot)*.5),at(d,post+k*reach*.42,level(line,post+k*reach*.42)-.3),.08,color)
      }
      if(row.forks){
        // Raking tubes at the outer edge spread from one foot to the truss.
        for(const k of [-1,1])b.rod('paint',at(d,far-.2,f+1.5),at(d+k*2.35,far+.45,level(line,far+.45)-.45),.085,paint)
        b.rod('paint',at(d,far-.2,f),at(d,far-.2,f+1.55),.12,paint)
        if(!stair)for(const k of [-1,1])b.rod('paint',b.coord(d,x,f+3.2),at(d,post+k*1.75,level(line,post+k*1.75)-.55),.12,survey.postColor??paint)
      }
      if(row.arches){
        // White hoops spring from the columns over the loop track to a
        // line of slender posts beside the retaining wall.
        const end=outer+2.5,from=post+.2,n=7
        for(let j=0;j<n;j++){
          const p=(k:number)=>at(d,from+(end-from)*k/n,4.55+1.85*Math.sin(Math.PI*(.1+.8*k/n)))
          b.rod('paint',p(j),p(j+1),.075,paint)
        }
        b.rod('paint',at(d,end,-.45),at(d,end,6.75),.1,paint)
        b.rod('paint',at(d,far+.1,6.05),at(d,end+.3,6.75),.055,paint)
      }
    }
    if(row.mast)for(const [u,v] of spans){
      const q=far-.62,n=Math.ceil((v-u)/2.1)
      for(const y of [.42,.78,1.12])b.sweep('paint',u,v,[[s*q-.022,f+y],[s*q,f+y+.044],[s*q+.022,f+y]],0x35568a,1,3.2,centre)
      for(let j=0;j<=n;j++)b.box('paint',u+(v-u)*j/n,centre(u+(v-u)*j/n)+s*q,f+.56,.045,1.12,.045,0x35568a)
    }
    if(row.screen!==undefined)louvers(b,a,z,s,outer+3.15,row.screen,centre)
    if(row.windbreak!==undefined)windbreak(b,a,z,s,outer+3.05,row.windbreak,centre)
    if(row.windows)outsideWall(b,a,z,s,outer+2.45,f,level(line,outer+2.3),centre)
  }
}

// Glass waiting rooms on the island and side platforms (2010s fit-out).
export function waitingRoom(b:Batch,d:number,x:number,f:number,color:number){
  const w=2.02,l=5.2,h=2.35
  for(const s of [-1,1]){
    b.box('glass',d,x+s*w/2,f+h/2,.03,h,l,color)
    b.box('glass',d+s*l/2,x,f+h/2,w,h,.03,color)
    for(let i=0;i<=4;i++)b.box('steel',d+(i/4-.5)*l,x+s*w/2,f+h/2,.07,h,.06,0xaeb4b5)
    b.box('steel',d,x+s*w/2,f+.05,.09,.1,l,0x8b9294)
  }
  b.box('base',d,x,f+h+.21,w+.16,.42,l+.16,0x343b43)
  for(let j=0;j<3;j++)b.box('steel',d,x,f+h+.08+j*.13,w+.19,.025,l+.19,0x5a626a)
  b.box('lamp',d,x,f+h-.03,.2,.03,l-.9,0xdce8f9)
}

const drinks=[0x7a3b22,0xd9d3c2,0x3f8a4e,0xc33a30,0x2d5f9e,0xd98b2b,0xe9e4d6,0x3a2a22,0x8fb7c4]
// Drink and snack machines side by side, without the operators' marks.
export function vendors(b:Batch,d:number,x:number,f:number,s:number,count=2,paint=[0x2f7d4b,0xd9d5bf],cabinet=false){
  for(let k=0;k<count;k++){
    const o=(k-(count>2?(count-1)/2:.5))*1.24,color=paint[k]
    b.box('paint',d+o,x,f+.93,.78,1.84,1.14,color)
    if(cabinet&&k===0){
      // Stock cabinet: a print over a plain door with a flush handle.
      b.box('paint',d+o,x+s*.395,f+1.42,.02,.5,.92,0x8fa9b5)
      b.box('steel',d+o,x+s*.392,f+1.11,.02,.02,1.1,0x8a8f92)
      b.box('rubber',d+o+.45,x+s*.395,f+.93,.02,.22,.05,0x2e3338)
      continue
    }
    b.box('light',d+o-.12,x+s*.395,f+1.24,.02,.98,.74,0xdfe6e4)
    // Four lit shelves of bottles and cans over a plain coloured card
    // (39449, 40223, 36826). The order of the colours is arbitrary.
    for(let i=0;i<4;i++){
      const y=f+.8+.235*i
      b.box('steel',d+o-.12,x+s*.412,y-.022,.02,.036,.72,0xc9ced0)
      for(let j=0;j<8;j++){
        const h=i?.165:.12
        b.box('base',d+o-.12+(j-3.5)*.086,x+s*.418,y+h/2,.034,h,.054,drinks[(i*5+j*3+k*4+(j>>1))%drinks.length])
      }
    }
    b.box('base',d+o-.27,x+s*.4,f+.61,.016,.2,.34,k?0x3d6fa3:0x2f8b5c)
    b.box('rubber',d+o-.12,x+s*.4,f+.32,.02,.2,.62,0x22262a)
    b.box('rubber',d+o+.42,x+s*.4,f+1.15,.02,.5,.18,0x2e3338)
    b.box('light',d+o+.42,x+s*.412,f+1.28,.012,.1,.12,0x9fd0b4)
  }
  if(count>1)b.face('shadow',d,x,f+.03,1.5,.72+1.24*count,0,0xffffff,-HALF)
}

// Geumchon: blue louvres on steel posts behind the loop tracks.
function louvers(b:Batch,a:number,z:number,s:number,q:number,color:number,centre:(d:number)=>number){
  b.sweep('cement',a,z,[[s*(q-.12),-1.2],[s*(q-.12),.95],[s*(q+.12),.95],[s*(q+.12),-1.2]],0xa09d96,2,3.2,centre)
  for(let y=1.1;y<4.7;y+=.3)b.sweep('paint',a,z,[[s*(q-.1),y],[s*(q+.05),y+.27]],color,2,3.2,centre)
  const n=Math.ceil((z-a)/4),step=(z-a)/n
  for(let i=0;i<=n;i++)b.box('paint',a+i*step,centre(a+i*step)+s*(q+.02),2.85,.16,3.9,.14,0x66798a)
}

// Ungilsan: green panes between white ribs on the viaduct parapets.
function windbreak(b:Batch,a:number,z:number,s:number,q:number,color:number,centre:(d:number)=>number){
  const line=[[0,.95],[0,2.7],[.2,3.6],[.7,4.35]] as const
  b.sweep('base',a,z,[[s*(q-.15),-1.2],[s*(q-.15),.95],[s*(q+.15),.95],[s*(q+.15),-1.2]],0xdad9d3,2,3.2,centre)
  b.sweep('glass',a,z,line.map(([o,y])=>[s*(q-o),y] as ProfilePoint),color,1,3.2,centre)
  for(const y of [1.85,2.7])b.sweep('paint',a,z,[[s*(q-.05),y-.03],[s*(q-.05),y+.03],[s*(q+.05),y+.03]],0xd5dad8,1,3.2,centre)
  const n=Math.ceil((z-a)/2.5),step=(z-a)/n
  for(let i=0;i<=n;i++)for(let j=1;j<line.length;j++){
    const d=a+i*step,at=([o,y]:readonly [number,number])=>b.coord(d,centre(d)+s*(q-o),y)
    b.rod('paint',at(line[j-1]),at(line[j]),.05,0xdfe3e1,.09)
  }
}

// Pyeongnaehopyeong: the shed walls stand outside the loop tracks.
function outsideWall(b:Batch,a:number,z:number,s:number,q:number,f:number,top:number,centre:(d:number)=>number){
  const sill=f+.95,head=f+2.7
  b.sweep('base',a,z,[[s*q,-1.3],[s*q,sill],[s*(q-.12),sill],[s*(q-.12),-1.3]],0xb9b8b2,2,3.2,centre)
  b.sweep('glass',a,z,[[s*q,sill],[s*q,head]],0xc7d6da,1,3.2,centre)
  b.sweep('base',a,z,[[s*q,head],[s*q,top],[s*(q-.1),top],[s*(q-.1),head]],0x9fa3a2,2,3.2,centre)
  for(const y of [sill,(sill+head)/2,head])
    b.sweep('paint',a,z,[[s*(q-.13),y-.035],[s*(q-.13),y+.035],[s*q,y+.035]],0xc9ccca,1,3.2,centre)
  const n=Math.ceil((z-a)/1.8),step=(z-a)/n
  for(let i=0;i<=n;i++){
    const d=a+i*step,main=i%4===0
    b.box('paint',d,centre(d)+s*(q-.08),main?(top-.4)/2:(sill+head)/2,main?.2:.08,main?top+.4:head-sill,main?.18:.06,0xb9bfbd)
  }
}

// Contact line under a shed. The middle pair hangs from the roof frames;
// loop tracks outside the islands get cantilever masts of their own.
export function canopyWires(b:Batch,st:Platform){
  const c=b.course,row=stationRoof(c.line.code,st.stop.code)!,top=6.32
  if(!c.line.train.wire)return
  supports(platformEnd(c,st,-1),platformEnd(c,st,1),d=>{
    const gap=gapAt(c,d),siding=sidingAt(c,d),loops=st.siding==='outer'||st.siding==='inner',edge=Math.min(0,siding)
    const x=gap/2,pair=st.siding==='outer'?[siding,gap-siding]:st.siding==='through'?[0,siding,gap-siding,gap]:[0,gap],half=x-pair[0]
    const near=half+st.edge,far=loops?x-edge-st.edge:near+5.3
    const line=row.shape({near,far,post:(near+far)/2})
    const hang=half+1.25
    b.box('steel',d,x,top,2*hang,.123,.32,0x797f81)
    for(const q of pair){
      const s=q<x?-1:1,y=level(line,Math.abs(q-x))-.2
      b.box('base',d,q,(top+y)/2,.09,y-top,.12,0x757f7f)
      b.box('steel',d,q,top+.093,.52,.086,.37,0x8b9294)
      suspension(b,d,q,s,top)
    }
    if(loops)for(const [q,s] of [[edge,-1],[gap-edge,1]]){
      if(!row.windows)b.pole('steel',d,q+s*2.72,3.2,.14,7.4,0xa2aaa8)
      b.box('steel',d,q+s*1.15,top,3.1,.14,.2,0x8d9694)
      suspension(b,d,q,s,top)
    }
  })
}
