import type {Color} from 'three'
import {tint,type Batch,type Shade} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Course,Platform} from '../../course.ts'
import {stationKey} from './ansan-line.ts'

// Train sheds of Lines 3 and 4 that cover the tracks as well as the
// platforms. docs/seoul-line34-platforms.md links the photographs. Shapes and
// finishes are read from those pictures. Heights, bay lengths and purlin
// spacings are estimates in metres above the rail head.

/** glass: white roof light, open: gap between the roofs, amber: aged
 * translucent sheet between ordinary decking, milk: translucent haunch. */
type Skin='deck'|'glass'|'open'|'amber'|'milk'
/** One roof slope from the ridge outwards. u is measured from the centre
 * line of the tracks when positive and from the outer wall when negative. */
type Slope=readonly [u:number,y:number,skin:Skin]
export type Shed=Readonly<{
  ridge:number
  slopes:readonly Slope[]
  bay:number
  steel:number
  deck:number
  /** Decking seen from the street, where it differs from plain grey sheet. */
  outside?:number
  /** Longitudinal purlins on every slope. */
  purlin:number
  /** Height of lamps and hanging signs. */
  hang:number
  /** Rows of columns: mid platform, near the edge or the wall, one
   * direction or none. */
  posts:'middle'|'edge'|'wall'|'none'|1|-1
  /** Broad legs beside the wall that bow outwards and carry the arch, with
   * coloured stripes as [height above the platform, size, colour]. */
  legs?:readonly (readonly [number,number,number])[]
  /** Radius of round clad columns. */
  column?:number
  /** Diagonal bars between the ribs of the glazed vault. */
  lattice?:boolean
  /** Roof light of clear wired glass. Others are milky sheet. */
  clear?:boolean
  /** Joints of a boarded ceiling. */
  boards?:number
  /** Lower chord and web members below each rafter. */
  truss?:number
  /** Chevron ties where the roof is open above the tracks. */
  ties?:boolean
  /** Dropped grid of beams above the platform. */
  grid?:number
  /** Pilasters against the outer wall, measured along the track. */
  pier?:readonly [width:number,color:number,tiles?:boolean]
  /** Coved lining between the wall and the roof. */
  cove?:number
  /** Name band along the top of the windows. */
  band?:number
  /** Outer wall where station-glazing.json has no entry. */
  wall?:Readonly<{panel:number,frame:number,sill:number,head:number,every:number,
    /** Colour and masonry below the windows, studs per bay above them. */
    low?:number,masonry?:'wall-brick'|'wall-square'|'wall-upright'|'wall-course',studs?:number,
    /** Other tiles in the masonry: upright lines one tile wide this far apart, or
     * single bricks strewn over the wall, this many to a metre. */
    lines?:readonly [every:number,color:number],strewn?:readonly [count:number,color:number],
    /** The masonry also covers the bays without windows. */
    full?:boolean}>
  /** Glass waiting room against the wall: frame and name panel. */
  booth?:readonly [frame:number,panel:number]
  /** End walls beside the track mouth. */
  end?:number
}>

const sheds:Readonly<Record<string,Shed>>={
  // Daegok. Green decking over the tracks. A grid of grey beams hangs
  // over the platform behind an orange edge beam, on white round columns.
  'K3/314':{ridge:8.35,slopes:[[1.5,7.86,'deck'],[2.7,7.47,'glass'],[-1.5,5.71,'deck'],[-0,5.2,'deck']],bay:5.4,steel:0x8b7d76,deck:0x6e8b67,
    purlin:2,hang:4.78,posts:'edge',grid:0xa7a6a8,band:0xd8703a},
  // Wondang. Plain gable on grey-green rafters. Yellowed sheets alternate
  // with decking around the ridge. The end walls frame the track mouth.
  'K3/316':{ridge:8.5,slopes:[[3.1,7.3,'amber'],[-0,5.06,'deck']],bay:5.8,steel:0x66756c,deck:0xa39c90,
    purlin:4,hang:4.86,posts:'none',pier:[.38,0x6f7f76],band:0xd0683a,end:0xd4d1c5,
    wall:{panel:0xd8d7d0,frame:0x8f9694,sill:2.3,head:3.5,every:1,low:0xdcdad2,masonry:'wall-square'}},
  // Sanggye. Arched rafters with bent haunches. A white ridge light and
  // short amber lights in the decking above both platforms.
  'K4/410':{ridge:8.75,slopes:[[1.55,8.62,'glass'],[4.1,7.92,'deck'],[-1.7,6.62,'amber'],[-.46,5.72,'deck'],[-0,4.98,'deck']],bay:5.1,steel:0xb9beac,deck:0x85827c,
    purlin:3,hang:4.86,posts:'none',pier:[.36,0xc6c9ba],
    wall:{panel:0xc9cdc0,frame:0x363c3c,sill:2.06,head:3.42,every:1,low:0xddd0bf,masonry:'wall-upright',lines:[.8,0xc98a5e]}},
  // Nowon. Blue lattice trusses below dark decking, a wide ridge light and
  // a cream cove above the tiled walls.
  'K4/411':{ridge:8.7,slopes:[[2.35,7.93,'glass'],[-1.35,5.75,'deck'],[-0,5.3,'deck']],bay:5.4,steel:0x33595f,deck:0x373e42,
    purlin:3,hang:4.72,posts:'none',truss:.74,pier:[.62,0xc9a88a,true],cove:0xd9d3c2,band:0x2f5f9a,booth:[0x4c4a4b,0x2a2f83],
    wall:{panel:0xdcc6b2,frame:0x8d9392,sill:2.24,head:3.86,every:2,low:0xdcc6b2,masonry:'wall-course',full:true}},
  // Dongjak. Brown-grey rafters and a narrow bright slot above the
  // tracks. White panels fill the walls apart from single windows.
  'K4/431':{ridge:8.05,slopes:[[1.42,7.82,'glass'],[-0,5.36,'deck']],bay:5.6,steel:0x94897f,deck:0x77736e,
    purlin:5,hang:4.8,posts:-1,pier:[.42,0xa39a90],
    wall:{panel:0xdfe2e2,frame:0x3f474d,sill:2.08,head:3.94,every:3}},
  // Sanbon. A single gable over both islands and the outer roads. Dark
  // green decking on pale blue rafters with a glazed ridge.
  'K4/444':{ridge:10.6,slopes:[[2.3,9.86,'glass'],[-0,5.9,'deck']],bay:6.4,steel:0x7d9ba4,deck:0x33493d,
    purlin:7,hang:4.9,posts:'middle',
    wall:{panel:0xd3cbb6,frame:0x5c6f78,sill:1.72,head:2.72,every:1}},
  // Surisan. The two roofs stop short of each other. Mint chevrons tie
  // their upper edges together above the tracks.
  'K4/445':{ridge:8.25,slopes:[[1.6,7.55,'open'],[-0,5.35,'deck']],bay:6.1,steel:0x3c9484,deck:0x8f8577,
    purlin:4,hang:4.82,posts:'middle',ties:true,pier:[.5,0x46a08f],
    wall:{panel:0xd9dcda,frame:0x33393c,sill:2.04,head:4.1,every:1}},
  // Buramsan. A blue lattice vault spans the tracks. Boarded flat ceilings
  // with round clad columns cover the platforms, over brick and windows.
  'K4/409':{ridge:8.7,slopes:[[1.5,8.42,'glass'],[2.7,7.7,'glass'],[3.5,6.5,'glass'],[3.62,4.98,'deck'],[-0,4.93,'deck']],bay:3.1,steel:0x4f86b0,deck:0xc1b9aa,
    purlin:0,hang:4.9,posts:'edge',clear:true,column:.43,lattice:true,boards:.24,
    wall:{panel:0xcfc5ae,frame:0x1f8f66,sill:2.12,head:3.52,every:1,low:0xb59a86,masonry:'wall-brick'}},
  // Chang-dong. Blue rafters under pale decking. The ridge light spans
  // both tracks and the windows sit above brown and white tiles.
  'K4/412':{ridge:8.8,slopes:[[2.5,7.75,'glass'],[-0,5.36,'deck']],bay:5.2,steel:0x24647c,deck:0x857e73,
    clear:true,purlin:3,hang:4.84,posts:'none',pier:[.42,0x1f6a8c],
    wall:{panel:0xcdc6b8,frame:0x4b565d,sill:2.12,head:3.46,every:1,low:0xe2e1da,masonry:'wall-brick',strewn:[5,0xb58d6a]}},
  // Sangnoksu. Arched pale blue ribs over two islands and four tracks.
  // Cream panels between studs fill the walls above a low window strip.
  'K4/448':{ridge:9.35,slopes:[[1.7,9.05,'glass'],[5.2,8.35,'deck'],[-3.6,7.15,'deck'],[-0,5.3,'deck']],bay:5.4,steel:0x6d9db4,deck:0x6f6b66,
    purlin:5,hang:4.9,posts:'middle',
    wall:{panel:0xd6ccb0,frame:0x5f8ea3,sill:2.02,head:2.98,every:1,studs:2}},
  // Gojan. Curved mint legs carry one arch from wall to wall. The decking
  // gives way to translucent sheet where the arch comes down beside the wall.
  'K4/451':{ridge:9,slopes:[[1.15,8.82,'glass'],[4.1,7.9,'deck'],[-2.5,6.75,'deck'],[-1.15,5.5,'deck'],[-.42,4.1,'milk'],[-0,2.3,'milk']],bay:4.4,steel:0x7fb8aa,deck:0x6f6a62,outside:0x6fb0d6,
    purlin:4,hang:4.9,posts:'none',legs:[[1.95,.2,0xa8362f],[1.77,.16,0xe4e6e2],[1.6,.18,0x3a7fb0]]},
  // Jungang. A gable drops to the column rows. Beyond them the roof rises
  // again and curves down to the walls in translucent sheet.
  'K4/450':{ridge:8.85,slopes:[[1.5,8.35,'glass'],[-3.05,6.3,'deck'],[-1.95,6.74,'deck'],[-.95,6.66,'milk'],[-.36,6.1,'milk'],[-.1,5.1,'milk'],[-0,3.9,'milk']],bay:4.6,steel:0x86ab92,deck:0x5d605d,
    purlin:4,hang:4.9,posts:'middle',
    wall:{panel:0xc9b98d,frame:0x6f9c80,sill:2.02,head:2.96,every:1,studs:3}},
  // Choji. Mint rafters and dark decking on a banded column row near the
  // wall. Beige sheeting surrounds the windows above cream tiles.
  'K4/452':{ridge:8.65,slopes:[[1.45,8.12,'glass'],[-0,5.24,'deck']],bay:5.6,steel:0x3f9484,deck:0x5c5a58,
    purlin:4,hang:4.86,posts:'wall',
    wall:{panel:0xb8a793,frame:0x3f9484,sill:2.16,head:3.72,every:2,low:0xd8d0c0,masonry:'wall-square',studs:2}},
  // Jeongwang. Close red ribs carry a glazed barrel over the tracks. Red
  // decking falls from it to the outer walls.
  'K4/455':{ridge:8.95,slopes:[[1.6,8.65,'glass'],[2.9,7.75,'glass'],[3.75,6.35,'glass'],[-0,5.1,'deck']],bay:2.6,steel:0xb04c50,deck:0x9c4a48,outside:0x8d7168,
    clear:true,purlin:4,hang:4.86,posts:'middle'}
}

export const lineShed=(c:Course,st:Platform):Shed|undefined=>sheds[stationKey(c.line.code,st.stop.code)]

type Point=[u:number,y:number,skin:Skin]
function section(shed:Shed,r:number):Point[]{
  return [[0,shed.ridge,shed.slopes[0][2]],
    ...shed.slopes.map(([u,y,skin]):Point=>[u>0?u:r+u,y,skin])]
}
/** The brown ground light of the open scene reddens everything seen from
 * below. Shift the decking the other way, so greys stay grey. */
const fromBelow=(c:Color)=>{const o=c.clone();o.r*=.8;o.g*=1.03;o.b*=1.26;return o}
/** Underside of the decking at a distance u from the centre line. */
export function shedHeight(shed:Shed,r:number,u:number){
  const p=section(shed,r)
  const i=Math.max(1,p.findIndex(q=>q[0]>=u-1e-9))
  const [a,y]=p[i-1],[z,h]=p[i]
  return y+(h-y)*Math.min(1,Math.max(0,(u-a)/(z-a)))
}
/** Horizontal beam of the overhead line, kept inside the roof. */
export function shedInset(shed:Shed,r:number,y:number){
  let u=r
  while(u>.5&&shedHeight(shed,r,u)<y+.36)u-=.1
  return r-u
}

// Survey colours are read from the shaded underside in daylight pictures.
// Raise them to a paint colour. The scene shades the underside again.
const paint=(color:number,k:number)=>{
  const c=tint(color,k),peak=Math.max(c.r,c.g,c.b)
  return peak>.86?c.multiplyScalar(.86/peak):c
}
const underside=2.6,frame=1.5
/** Daylight passes through the sheet. A plain white would turn grey on the
 * shaded inner face. */
const sheet=(color:number)=>tint(color,2.1)
const cover=.035
export function buildLineShed(b:Batch,shed:Shed,aprons:readonly {left:number,right:number,fence:number}[],
  lo:number,hi:number,a:number,z:number,f:number,ceilings:readonly [number|undefined,number|undefined]){
  const c=(lo+hi)/2,r=(hi-lo)/2,points=section(shed,r)
  const n=Math.ceil((z-a)/shed.bay),pitch=(z-a)/n
  const steel=paint(shed.steel,frame)
  for(const k of [-1,1]){
    const x=(u:number)=>c+k*u
    const deck=fromBelow(paint(ceilings[k<0?0:1]??shed.deck,underside))
    for(let j=1;j<points.length;j++){
      const [u,y]=points[j-1],[v,h,skin]=points[j],length=Math.hypot(v-u,h-y)
      const at=(t:number)=>u+(v-u)*t,up=(t:number)=>y+(h-y)*t
      if(skin==='open'){
        // Upstand on the free edge of the roof.
        b.sweep('base',a,z,[[x(v),h-.17],[x(v),h+.36],[x(v+.09),h+.36]],0xdadeda)
      }else if(skin==='glass'||skin==='milk'){
        const clear=skin==='glass'&&shed.clear
        b.sweep(clear?'glass':'dangsan-skylight',a,z,[[x(u),y],[x(v),h]],clear?0xeef4f3:sheet(skin==='milk'?0xf2f3e6:0xf2f5f3))
        b.sweep('paint',a,z,[[x(v-.05),h+.05],[x(v-.05),h-.15],[x(v+.05),h-.15],[x(v+.05),h+.05]],steel)
        // Glazing bars on the curved sides.
        if(shed.legs&&skin==='milk')for(let i=1,rows=Math.round(length/.55);i<rows;i++){
          const q=x(at(i/rows)-.03),w=up(i/rows)
          b.sweep('paint',a,z,[[q,w+.025],[q,w-.025]],steel)
        }
      }else{
        const lay=(from:number,to:number)=>{
          b.sweep('base',from,to,[[x(u),y],[x(v),h]],shed.outside??0x7b8280)
          b.sweep('base',from,to,[[x(u),y-cover],[x(v),h-cover]],deck)
        }
        if(skin==='amber')for(let i=0;i<n;i++){
          // Two aged sheets to a bay, with decking between them.
          const d=a+i*pitch
          for(const [from,to] of [[0,.14],[.44,.56],[.86,1]])lay(d+from*pitch,d+to*pitch)
          for(const [from,to] of [[.14,.44],[.56,.86]])
            b.sweep('dangsan-skylight',d+from*pitch,d+to*pitch,[[x(u),y],[x(v),h]],sheet(0xe2ae74))
        }else lay(a,z)
        const rows=shed.purlin&&Math.max(1,Math.round(shed.purlin*length/r))
        for(let i=1;i<=rows;i++){
          const t=(i-.5)/rows,q=x(at(t)),w=up(t)-cover
          b.sweep('paint',a,z,[[q-.034,w],[q-.034,w-.09],[q+.034,w-.09],[q+.034,w]],steel)
        }
      }
      for(let i=0;i<=n;i++){
        if(skin==='open')break
        const d=a+i*pitch
        if(shed.lattice&&skin==='deck')break
        b.rod('paint',b.coord(d,x(u),y-.16),b.coord(d,x(v),h-.16),skin==='deck'||skin==='amber'?.13:.09,steel,skin==='deck'||skin==='amber'?.2:.1)
      }
    }
    if(shed.legs){
      // The foot stands on the platform, the knee nearly touches the wall.
      const leg:[number,number][]=[[1.25,f],[.95,f+.9],[.8,f+1.8],[.95,f+2.8],[1.5,f+3.75],[2.5,shedHeight(shed,r,r-2.5)-.2]]
      // One slab between two points of the leg, square to the track.
      const slab=(d:number,[p,u]:[number,number],[q,v]:[number,number],deep:number,wide:number,color:Shade)=>
        b.box('paint',d,x(r-(p+q)/2),(u+v)/2,deep,Math.hypot(p-q,v-u)+.05,wide,color,0,0,Math.atan2(k*(q-p),v-u))
      const on=(h:number):[number,number]=>{const i=leg.findIndex(([,y])=>y>=h),[p,u]=leg[i-1],[q,v]=leg[i];return [p+(q-p)*(h-u)/(v-u),h]}
      for(let i=1;i<n;i++){
        const d=a+i*pitch
        for(let j=1;j<leg.length;j++)slab(d,leg[j-1],leg[j],.26,j===1?.42:.3+.06*j,steel)
        for(const [h,size,color] of shed.legs)slab(d,on(f+h-size/2),on(f+h+size/2),.29,.51,color)
        b.box('steel',d,x(r-1.24),f+.03,.4,.06,.46,0x8c9391)
      }
    }
    if(shed.lattice)for(let j=1;j<points.length&&points[j][2]==='glass';j++){
      const [u,y]=points[j-1],[v,h]=points[j]
      for(let i=0;i<n;i++){
        const d=a+i*pitch
        for(const [p,q] of [[d,d+pitch],[d+pitch,d]])b.rod('paint',b.coord(p,x(u),y-.09),b.coord(q,x(v),h-.09),.04,steel,.04)
      }
    }
    if(shed.boards){
      const [u,y]=points[points.length-2]
      for(let q=u+shed.boards;q<r-.1;q+=shed.boards)
        b.sweep('base',a,z,[[x(q),y-cover-.012],[x(q+.022),y-cover-.012]],0x6e6a61)
    }
    const [,eave]=points[points.length-1]
    b.sweep('paint',a,z,[[x(r),eave-.18],[x(r),eave+.14],[x(r+.2),eave+.14],[x(r+.2),eave-.02]],0x8d9494)
    if(shed.ties){
      const [u,y]=points[1]
      for(let i=0;i<=n;i++){
        const d=a+i*pitch
        b.rod('paint',b.coord(d,x(0),shed.ridge),b.coord(d,x(u),y-.05),.12,steel,.19)
      }
    }
    if(shed.truss){
      const depth=shed.truss
      // Lattice from the wall to the ridge light, then a level lower chord.
      const start=points[1][0],end=points[points.length-2][0],m=5
      const under=(u:number)=>shedHeight(shed,r,u)-.2
      const at=(j:number)=>start+(end-start)*j/m
      for(let i=0;i<=n;i++){
        const d=a+i*pitch
        for(let j=0;j<m;j++){
          const u=at(j),v=at(j+1)
          b.rod('paint',b.coord(d,x(u),under(u)-depth),b.coord(d,x(v),under(v)-(j===m-1?0:depth)),.066,steel,.066)
          b.rod('paint',b.coord(d,x(u),under(u)-(j%2?0:depth)),b.coord(d,x(v),under(v)-(j%2?depth:0)),.044,steel,.044)
        }
        const y=under(start)-depth
        b.rod('paint',b.coord(d,x(0),y),b.coord(d,x(start),y),.066,steel,.066)
        b.rod('paint',b.coord(d,x(0),shed.ridge-.2),b.coord(d,x(start),y),.044,steel,.044)
      }
    }
    if(shed.pier){
      const [w,color,tiles]=shed.pier,tile=finishPitch['wall-square'],at=Math.round((a+z)/2/tile)*tile
      for(let i=0;i<=n;i++)b.box('paint',a+i*pitch,x(r-.12),(f+eave-.2)/2,.24,eave-.2-f,w,color)
      // Tiles only show on the broad face towards the platform.
      if(tiles)for(let i=0;i<=n;i++){
        const d=a+i*pitch,q=x(r-.244)
        b.sweep('wall-square',d-w/2,d+w/2,[[q,f],[q,eave-.2]],color,tile,3.2,undefined,undefined,false,undefined,at)
      }
    }
    if(shed.cove)b.sweep('base',a,z,[[x(r-.1),4.12],[x(r-.22),4.62],[x(r-.62),5.02],[x(r-1.3),5.22]],shed.cove)
    if(shed.band)b.sweep('paint',a,z,[[x(r-.14),3.93],[x(r-.14),4.22]],shed.band)
    if(shed.wall)wall(b,shed.wall,x,r,a,z,f,eave,n)
    if(shed.end!==undefined){
      const inner=r-(aprons.length?Math.abs(aprons[0].right-aprons[0].left):5.3)
      for(const d of [a,z]){
        const p=(u:number,y:number)=>b.coord(d,x(u),y)
        b.quad('base',p(inner,f),p(r,f),p(r,eave),p(inner,shedHeight(shed,r,inner)-.04),shed.end)
        for(let u=inner+.6;u<r;u+=.6)b.box('steel',d,x(u),(f+shedHeight(shed,r,u))/2,.022,shedHeight(shed,r,u)-f-.1,.05,0x9a9c95)
      }
    }
  }
  if(shed.slopes[0][2]==='glass')b.sweep('paint',a,z,[[c-.07,shed.ridge+.03],[c-.07,shed.ridge-.2],[c+.07,shed.ridge-.2],[c+.07,shed.ridge+.03]],steel)
  for(const {left,right} of aprons){
    const width=right-left,mid=(left+right)/2,side=mid<c?-1:1
    // Rods from the roof to the two lamp channels.
    for(let i=0;i<n;i++)for(const k of [-1,1]){
      const q=mid+k*(width/2-1.08),top=shedHeight(shed,r,Math.abs(q-c))
      if(!shed.grid)b.box('steel',a+(i+.5)*pitch,q,(top+shed.hang)/2,.028,top-shed.hang,.028,0x6c7173)
    }
    if(!shed.grid)continue
    const inner=side<0?right-.62:left+.62,outer=side<0?left:right
    const w=Math.abs(outer-inner),q=(inner+outer)/2,m=Math.ceil((z-a)/1.15)
    for(let i=0;i<=m;i++)b.box('paint',a+(z-a)*i/m,q,shed.hang+.13,w,.2,.075,shed.grid)
    for(const t of [.25,.75])b.sweep('paint',a,z,[[outer+(inner-outer)*t-.05,shed.hang+.25],[outer+(inner-outer)*t-.05,shed.hang+.33],[outer+(inner-outer)*t+.05,shed.hang+.33]],shed.grid)
    b.sweep('paint',a,z,[[inner,shed.hang],[inner,shed.hang+.34],[inner+side*.1,shed.hang+.34],[inner+side*.1,shed.hang]],shed.band??shed.steel)
    for(let i=0;i<=n;i++){
      const top=shedHeight(shed,r,Math.abs(inner-c))-.1
      b.box('paint',a+i*pitch,inner,(top+shed.hang+.3)/2,.12,top-shed.hang-.3,.12,steel)
    }
  }
}

/** Platforms where the building over the tracks interrupts the roof: only
 * the outer walls go on, up to its floor, and rods to the lamp channels. */
export function shedUnderDeck(b:Batch,shed:Shed,aprons:readonly {left:number,right:number}[],lo:number,hi:number,a:number,z:number,f:number,soffit:number){
  const c=(lo+hi)/2,r=(hi-lo)/2,n=Math.ceil((z-a)/shed.bay),pitch=(z-a)/n
  if(shed.wall)for(const k of [-1,1])wall(b,shed.wall,u=>c+k*u,r,a,z,f,soffit,n)
  for(const {left,right} of aprons)for(let i=0;i<n;i++)for(const k of [-1,1])
    b.box('steel',a+(i+.5)*pitch,(left+right)/2+k*((right-left)/2-1.08),(soffit+shed.hang)/2,.028,soffit-shed.hang,.028,0x6c7173)
}

function wall(b:Batch,w:NonNullable<Shed['wall']>,x:(u:number)=>number,r:number,a:number,z:number,f:number,eave:number,n:number){
  // The skin stands proud of the platform slab behind it.
  const face=x(r-.12),out=x(r+.045)
  b.sweep(w.masonry??'base',a,z,[[out,-1.42],[out,w.sill],[face,w.sill],[face,f]],w.low??w.panel,w.masonry?finishPitch[w.masonry]:1)
  if(w.masonry&&(w.lines||w.strewn)){
    // The courses are counted from the foot of the outer skin.
    const near=face+(face-out)*.03,rise=w.lines?.2:.1,run=w.lines?.1:.2,tile=finishPitch[w.masonry]
    const first=(w.sill+1.42+Math.abs(face-out))%rise,top=w.sill+first-rise
    const [every,color]=w.lines??[1/w.strewn![0],w.strewn![1]],rows=Math.floor((top-f)/rise)
    for(let i=0,d=a+.3;d<z-.5;d=a+.3+every*++i){
      if(w.lines){
        const at=Math.round(d/run)*run
        b.sweep(w.masonry,at,at+run,[[near,top],[near,f]],color,tile,3.2,undefined,undefined,false,undefined,at)
      }else{
        // Every other course is laid half a brick further on.
        const k=(i*7+(i>>2)*5)%rows,up=Math.round((w.sill+1.42+Math.abs(face-out)-first)/rise)+1+k
        const at=(Math.round(d/run)+(up%2?.5:0))*run,wide=run*(i%5?1:2)
        b.sweep(w.masonry,at,at+wide,[[near,top-k*rise],[near,top-(k+1)*rise]],color,tile,3.2,undefined,undefined,false,undefined,at)
      }
    }
  }
  b.sweep('base',a,z,[[face,w.head],[out,w.head],[out,eave],[face,eave],[face,w.head]],w.panel)
  b.sweep('glass',a,z,[[out,w.sill],[out,w.head]],0xb8d0dc)
  for(const y of [w.sill,w.head])b.sweep('paint',a,z,[[face+(face-out)*.08,y-.045],[face+(face-out)*.08,y+.045],[out,y+.045]],w.frame)
  const pitch=(z-a)/n
  for(let i=0;i<n;i++){
    const d=a+(i+.5)*pitch
    if(i%w.every!==w.every>>1){
      if(w.full&&w.masonry)b.sweep(w.masonry,d-pitch/2,d+pitch/2,[[face,w.head+.02],[face,w.sill-.02]],w.panel,finishPitch[w.masonry])
      else b.box('base',d,(face+out)/2,(w.sill+w.head)/2,.14,w.head-w.sill-.09,pitch,w.panel)
      continue
    }
    b.box('paint',d,(face+out)/2,w.sill+(w.head-w.sill)*.42,.1,.055,pitch,w.frame)
    for(let j=-1;j<=1;j++)b.box('paint',d+j*pitch/3.4,(face+out)/2,(w.sill+w.head)/2,.1,w.head-w.sill,.06,w.frame)
  }
  if(w.studs)for(let i=0;i<=n*w.studs;i++){
    const d=a+i*pitch/w.studs
    b.box('paint',d,face+(face-out)*.2,(w.head+eave)/2,.09,eave-w.head,.07,w.frame)
  }
  // Panel joints above and below the windows.
  for(const y of [(w.head+eave)/2,(f+w.sill)/2])b.sweep('steel',a,z,[[face+(face-out)*.03,y],[face+(face-out)*.03,y+.018]],0x9b9f9d)
}

// Jichuk. Two slopes rise outwards from a valley over one row of columns.
// Tapered rafters, exposed purlins and the orange name strip below the
// valley follow the platform photographs. Spacings are estimated.
export const butterfly=(c:Course,st:Platform)=>c.line.code==='K3'&&st.stop.code==='319'
export const valley=5.02,rise=.92
export function butterflyRoof(b:Batch,a:number,z:number,center:number,span:number,ceiling:number,steel:number){
  const half=span/2,n=Math.ceil((z-a)/5),pitch=(z-a)/n
  for(const k of [-1,1]){
    const x=(u:number)=>center+k*u,y=(u:number)=>valley+rise*u/half
    b.sweep('base',a,z,[[x(0),y(0)+.12],[x(half),y(half)+.12]],0x737c7a)
    b.sweep('base',a,z,[[x(0),y(0)+.08],[x(half),y(half)+.08]],paint(ceiling,underside))
    b.sweep('paint',a,z,[[x(half),y(half)-.17],[x(half),y(half)+.19],[x(half-.08),y(half)+.19]],0xc9c3b4)
    for(let j=0;j<4;j++){
      const u=half*(j+.75)/4.1,q=x(u),h=y(u)+.08
      b.sweep('paint',a,z,[[q-.04,h],[q-.04,h-.12],[q+.04,h-.12],[q+.04,h]],steel)
    }
    for(let i=0;i<=n;i++){
      const d=a+i*pitch
      // Deep at the column, shallow at the tip.
      b.rod('paint',b.coord(d,x(.1),y(.1)-.2),b.coord(d,x(half*.52),y(half*.52)-.11),.17,steel,.17)
      b.rod('paint',b.coord(d,x(half*.5),y(half*.5)-.09),b.coord(d,x(half-.05),y(half)-.05),.1,steel,.16)
    }
  }
  b.sweep('paint',a,z,[[center-.13,valley+.1],[center-.13,valley-.3],[center+.13,valley-.3],[center+.13,valley+.1]],steel)
  b.sweep('paint',a,z,[[center-.07,3.92],[center-.07,4.26],[center+.07,4.26],[center+.07,3.92],[center-.07,3.92]],0xd98a35)
  for(let i=0;i<n;i++)b.box('steel',a+(i+.5)*pitch,center,(4.26+valley-.3)/2,.04,valley-.3-4.26,.04,0x6f7474)
}

// Banwol. A translucent barrel vault runs along the middle of each
// platform between two flat eaves.
export const vaulted=(c:Course,st:Platform)=>c.line.code==='K4'&&st.stop.code==='447'
export function vaultRoof(b:Batch,a:number,z:number,center:number,span:number,y:number,steel:number,fascia:number){
  const half=span/2,w=half*.5,m=8,n=Math.ceil((z-a)/3.65),pitch=(z-a)/n
  const point=(j:number)=>{
    const t=Math.PI*j/m
    return [center-w*Math.cos(t),y+.2+1.16*Math.sin(t)] as [number,number]
  }
  for(let j=0;j<m;j++){
    const p=point(j),q=point(j+1)
    b.sweep('dangsan-skylight',a,z,[p,q],sheet(0xf0f2dc))
    if(j)b.sweep('paint',a,z,[[p[0]-.024,p[1]],[p[0]-.024,p[1]-.07],[p[0]+.024,p[1]-.07],[p[0]+.024,p[1]]],steel)
    for(let i=0;i<=n;i++){
      const d=a+i*pitch
      b.rod('paint',b.coord(d,p[0],p[1]-.05),b.coord(d,q[0],q[1]-.05),.05,steel,.08)
    }
  }
  for(const k of [-1,1]){
    const x=(u:number)=>center+k*u
    b.sweep('base',a,z,[[x(w),y+.24],[x(half),y+.34]],0x5f7f94)
    b.sweep('base',a,z,[[x(w),y+.2],[x(half),y+.3]],0x8b9290)
    b.sweep('paint',a,z,[[x(half),y+.02],[x(half),y+.44],[x(half-.08),y+.44]],fascia)
    b.sweep('paint',a,z,[[x(w-.07),y-.14],[x(w-.07),y+.26],[x(w+.07),y+.26],[x(w+.07),y-.14]],steel)
    for(let i=0;i<=n;i++)b.rod('paint',b.coord(a+i*pitch,x(w),y+.08),b.coord(a+i*pitch,x(half-.06),y+.2),.07,steel,.1)
  }
}

// Singil Oncheon and Oido. A shallow blue arch on slender ribs stands on
// one column row of each platform. The eaves stay level.
export const arched=(c:Course,st:Platform)=>['K4/454','K4/456'].includes(stationKey(c.line.code,st.stop.code))
export function archRoof(b:Batch,a:number,z:number,center:number,span:number,y:number,ceiling:number,steel:number,fascia:number){
  const half=span/2,m=8,n=Math.ceil((z-a)/3.7),pitch=(z-a)/n
  const point=(j:number,drop=0):[number,number]=>[center-half+span*j/m,y+.12+1.02*Math.sin(Math.PI*j/m)-drop]
  const line=(drop:number)=>Array.from({length:m+1},(_,j)=>point(j,drop))
  b.sweep('base',a,z,line(-.05),0x3f6d9d)
  b.sweep('base',a,z,line(0),paint(ceiling,underside))
  for(let j=1;j<m;j++){
    const [x,h]=point(j)
    b.sweep('paint',a,z,[[x-.03,h],[x-.03,h-.09],[x+.03,h-.09],[x+.03,h]],steel)
  }
  for(let i=0;i<=n;i++)for(let j=0;j<m;j++)
    b.rod('paint',b.coord(a+i*pitch,...point(j,.14)),b.coord(a+i*pitch,...point(j+1,.14)),.1,steel,.13)
  for(const k of [-1,1]){
    const x=center+k*half
    b.sweep('paint',a,z,[[x,y-.08],[x,y+.24],[x-k*.08,y+.24]],fascia)
    b.sweep('paint',a,z,[[x-k*.2,y+.1],[x-k*.2,y-.07],[x-k*.31,y-.07],[x-k*.31,y+.1]],steel)
  }
}
/** Curved arms from a column to the arch above. */
export function archArms(b:Batch,d:number,center:number,span:number,y:number,steel:number){
  const reach=span*.36
  for(const k of [-1,1]){
    let p=b.coord(d,center,y-1.12)
    for(const [u,h] of [[.2,-.62],[.5,-.18],[1,.52]]){
      const q=b.coord(d,center+k*reach*u,y+h)
      b.rod('paint',p,q,.11,steel,.15)
      p=q
    }
  }
}

// Hanyang University at Ansan and Ansan. Lattice frames carry two shallow
// slopes with a strip of yellowed roof light along the column row.
export const latticed=(c:Course,st:Platform)=>['K4/449','K4/453'].includes(stationKey(c.line.code,st.stop.code))
export function latticeRoof(b:Batch,a:number,z:number,center:number,span:number,y:number,ceiling:number,steel:number,fascia:number){
  const half=span/2,n=Math.ceil((z-a)/6.4),pitch=(z-a)/n,m=5,light=.46
  const at=(u:number)=>y+.96-.52*u/half
  for(const k of [-1,1]){
    const x=(u:number)=>center+k*u
    b.sweep('base',a,z,[[x(light),at(light)+.05],[x(half),at(half)+.05]],0x7b8280)
    b.sweep('base',a,z,[[x(light),at(light)],[x(half),at(half)]],paint(ceiling,underside))
    b.sweep('dangsan-skylight',a,z,[[x(0),at(0)+.12],[x(light),at(light)+.06]],sheet(0xe9d38f))
    b.sweep('paint',a,z,[[x(half),y+.12],[x(half),y+.56],[x(half-.09),y+.56]],fascia)
    for(let j=1;j<=3;j++){
      const u=light+(half-light)*(j-.4)/3,h=at(u)
      b.sweep('paint',a,z,[[x(u-.035),h],[x(u-.035),h-.09],[x(u+.035),h-.09],[x(u+.035),h]],steel)
    }
    // One longitudinal lattice stands half way to the eave.
    const q=x(half*.5),top=at(half*.5)-.1,foot=y+.1
    b.sweep('paint',a,z,[[q-.03,foot],[q-.03,foot+.06],[q+.03,foot+.06],[q+.03,foot]],steel)
    for(let i=0;i<n;i++){
      const d=a+i*pitch
      for(let j=0;j<4;j++)b.rod('paint',b.coord(d+pitch*j/4,q,j%2?top:foot),b.coord(d+pitch*(j+1)/4,q,j%2?foot:top),.028,steel,.028)
    }
    for(let i=0;i<=n;i++){
      const d=a+i*pitch
      b.rod('paint',b.coord(d,x(0),y+.04),b.coord(d,x(half-.1),y+.32),.042,steel,.055)
      b.rod('paint',b.coord(d,x(0),at(0)-.1),b.coord(d,x(half-.1),at(half)-.06),.042,steel,.055)
      for(let j=0;j<m;j++){
        const u=(half-.1)*j/m,v=(half-.1)*(j+1)/m,low=(q:number)=>y+.04+.28*q/(half-.1),high=(q:number)=>at(q)-.08
        b.rod('paint',b.coord(d,x(u),j%2?low(u):high(u)),b.coord(d,x(v),j%2?high(v):low(v)),.028,steel,.028)
      }
    }
  }
}

/** Framed glass room with a bench along the wall and a sliding door.
 * s points from the platform to the wall, x lies on the wall. */
export function waitingBooth(b:Batch,d:number,x:number,s:number,f:number,[frame,panel]:NonNullable<Shed['booth']>){
  const w=1.9,l=5.4,h=2.36,front=x-s*w,mid=x-s*w/2
  for(const u of [-l/2,-.62,.62,l/2])b.box('paint',d+u,front,f+h/2,.11,h,.11,frame)
  for(const k of [-1,1]){
    b.box('glass',d+k*(l/4+.31),front,f+h/2,.03,h-.1,l/2-.72,0xb9ccd2)
    b.box('glass',d+k*l/2,mid,f+h/2,w-.1,h-.1,.03,0xb9ccd2)
    b.box('paint',d+k*l/2,mid,f+.05,w,.1,.1,frame)
    b.box('paint',d+k*(l/4+.31),front,f+.05,.1,.1,l/2-.62,frame)
    b.box('paint',d+k*l/2,mid,f+1.12,w,.06,.05,frame)
    b.box('steel',d+k*.08,front-s*.05,f+1.1,.04,.5,.035,0xb8bcbd)
  }
  b.box('glass',d,front-s*.02,f+h/2,.03,h-.1,1.13,0xc8d6da)
  b.box('paint',d,mid,f+h+.17,w+.12,.34,l+.12,frame)
  b.box('paint',d,front-s*.068,f+h+.17,.015,.25,2.6,panel)
  b.box('lamp',d,mid,f+h-.02,.16,.03,l-1.4,0xe8f0ff)
  b.box('base',d,x-s*.32,f+.41,.46,.07,l-.9,0xe4e2dc)
  b.box('base',d,x-s*.26,f+.19,.3,.38,l-1.1,0xcfcac0)
}
/** Jichuk: waiting room of bare steel sheet and glass in the middle of the
 * island. The panes stand on sheet up to the knee and the corners are closed. */
export function steelRoom(b:Batch,d:number,x:number,f:number){
  const w=1.5,l=3.1,h=2.5,sheet=0xa9acab
  for(const s of [-1,1]){
    for(const k of [-1,1]){
      b.box('steel',d+k*(l-.3),x+s*w,f+h/2,.07,h,.6,sheet)
      b.box('steel',d+k*l,x+s*(w-.35),f+h/2,.7,h,.07,sheet)
      b.box('steel',d+k*1.72,x+s*w,f+.42,.06,.84,1.86,sheet)
      b.box('glass',d+k*1.72,x+s*w,f+1.64,.03,1.54,1.86,0xb9d0d0)
      b.box('steel',d+k*.76,x+s*w,f+h/2,.08,h,.07,sheet)
    }
    b.box('glass',d,x+s*w,f+1.2,.03,2.3,1.46,0xc4d6d6)
  }
  // The ends are glazed between the closed corners.
  for(const k of [-1,1]){
    b.box('steel',d+k*l,x,f+.42,1.6,.84,.06,sheet)
    b.box('glass',d+k*l,x,f+1.64,1.6,1.54,.03,0xb9d0d0)
  }
  b.box('steel',d,x,f+h+.08,2*w+.2,.2,2*l+.2,0x9b9e9d)
  b.box('lamp',d,x,f+h-.03,.16,.03,l,0xe8f0ff)
  for(const s of [-1,1])b.box('paint',d,x+s*.3,f+.42,.42,.06,2.6,0x3f5f7a)
  b.box('steel',d,x,f+.2,.5,.38,2.2,0x5a5f62)
}
