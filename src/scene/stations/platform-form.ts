import * as T from 'three'
import {type Batch,PI,type ProfilePoint,random} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import {finishPitch} from '../platform-finish.ts'
import {ribbedWall} from './ribbed-wall.ts'
import rows from '../../seoul/platform-form.json' with {type:'json'}

// Ceilings, floors and wall bases that set a station apart from the shared
// flat room. Heights are above the platform, estimated from photographs
// against 2.1 m screen-door leaves. Sources in docs/seoul-platform-form.md.
export type Ceiling='flat'|'beams'|'gable'|'raised'|'vault'|'scoop'|'cove'|'cavern'
export type Floor='checker'|'fan'|'patch'|'clay'|'spot'|'marble'|'grid'|'lattice'
/** Open metal ceilings: long slats over the whole platform, square patches
 * behind the columns, or rafts hung below the panels along the wall. */
export type Grille='all'|'patch'|'raft'
type Row={route:string,ids:string[],ceiling?:Ceiling,panel?:string,inner?:string,floor?:Floor,dado?:string,dadoHeight?:number,dadoStone?:'marble',lamps?:'cone',height?:number,rise?:number,stripe?:string,cross?:string,upper?:string,skirt?:string,pier?:string,pierLow?:string,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:string,band?:string,core?:string,coreShape?:'bore',between?:string,ribs?:string,bars?:string,pad?:string,grille?:string,grilleAt?:Grille,collar?:string,course?:string,reach?:number,trail?:number[],trailTone?:string,crossGap?:number,conduit?:boolean,spots?:boolean,tray?:boolean,tube?:false,lean?:number,doorLines?:string,doorLineWidth?:number,dots?:string,chequer?:string,crown?:number,bay?:number,crossStep?:number,crossWidth?:number,trailWidth?:number,slots?:number,lampStep?:number}
export type Form=Readonly<{ceiling?:Ceiling,panel?:number,inner?:number,floor?:Floor,dado?:number,dadoHeight:number,dadoStone?:'marble',lamps?:'cone',height:number,rise?:number,stripe?:number,cross?:number,upper?:number,skirt?:number,pier?:number,pierLow?:number,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:number,band?:number,core?:number,coreShape?:'bore',between?:number,ribs?:number,bars?:number,pad?:number,grille?:number,grilleAt?:Grille,collar?:number,course?:number,reach?:number,trail?:readonly number[],trailTone?:number,crossGap?:number,conduit?:boolean,spots?:boolean,tray?:boolean,tube?:false,lean?:number,doorLines?:number,doorLineWidth?:number,dots?:number,chequer?:number,crown?:number,bay?:number,crossStep?:number,crossWidth?:number,trailWidth?:number,slots?:number,lampStep?:number}>
const hex=(s?:string)=>s===undefined?undefined:parseInt(s.slice(1),16)
const merged=new Map<string,Row>()
for(const r of rows as Row[])for(const id of r.ids)merged.set(r.route+'/'+id,{...merged.get(r.route+'/'+id),...r})
const forms=new Map<string,Form>()
for(const [key,r] of merged)forms.set(key,{
  ceiling:r.ceiling,panel:hex(r.panel),inner:hex(r.inner),floor:r.floor,dado:hex(r.dado),dadoHeight:r.dadoHeight??1.1,dadoStone:r.dadoStone,lamps:r.lamps,height:r.height??3.3,rise:r.rise,
  stripe:hex(r.stripe),cross:hex(r.cross),upper:hex(r.upper),
  skirt:hex(r.skirt),pier:hex(r.pier),pierLow:hex(r.pierLow),pierShape:r.pierShape,outer:r.outer,outerTop:hex(r.outerTop),band:hex(r.band),core:hex(r.core),coreShape:r.coreShape,between:hex(r.between),ribs:hex(r.ribs),bars:hex(r.bars),pad:hex(r.pad),grille:hex(r.grille),grilleAt:r.grilleAt,collar:hex(r.collar),course:hex(r.course),reach:r.reach,trail:r.trail,trailTone:hex(r.trailTone),crossGap:r.crossGap,conduit:r.conduit,spots:r.spots,tray:r.tray,tube:r.tube,lean:r.lean,doorLines:hex(r.doorLines),doorLineWidth:r.doorLineWidth,dots:hex(r.dots),chequer:hex(r.chequer),crown:r.crown,bay:r.bay,crossStep:r.crossStep,crossWidth:r.crossWidth,trailWidth:r.trailWidth,slots:r.slots,lampStep:r.lampStep
})
/** Branch trains to Macheon share the platforms of Line 5. */
export function platformForm(route:string,id:string){return forms.get(route.replace(/^K5M$/,'K5')+'/'+id)}

/** Tint for the yellow tactile paving, the median of 55 platform photographs. */
export const agedYellow=new T.Color(.86,.72,2.4)
/** Repeat of each floor pattern in metres: 0.4 m black and white stones,
 * fans of small setts 0.6 m across, 0.3 m clay tiles with odd patches,
 * plain yellow-brown clay, pale 0.4 m stones with a few black ones, 0.2 m
 * pink tiles in fours between single rows of grey stone. Then the open
 * ceilings: a square metal grid 0.15 m wide and slats 0.1 m apart. */
const floorPitch={checker:1.6,fan:1.2,patch:4.8,clay:2.4,spot:4.8,lattice:2,grille:1.2,louver:1.2} as const
export const formKeys=['floor-checker','floor-fan','floor-patch','floor-clay','floor-spot','floor-lattice','panel-grille','panel-louver']
const drawFloor:Record<keyof typeof floorPitch,(c:CanvasRenderingContext2D,rng:()=>number)=>void>={
  checker(c){
    c.fillStyle='#77746f';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=(i+j)%2?'#26262a':'#eeeeea';c.fillRect(i*128+1,j*128+1,126,126)
    }
  },
  fan(c){
    const R=128,tones=['#bbaea9','#c4b6b1','#b2a5a0','#bfb0ab']
    c.lineWidth=2;c.strokeStyle='#94827d'
    // Rows overlap downwards, so every fan hides the foot of the last row.
    for(let row=-2;row<10;row++)for(let col=-1;col<3;col++){
      const x=col*2*R+(row&1?R:0),y=row*R/2
      const shade=[0,1,2,3].map(k=>tones[(k*3+(row&7)+(col&1))%4])
      for(let ring=0;ring<4;ring++){
        const radius=R*(4-ring)/4
        c.fillStyle=shade[ring];c.beginPath();c.arc(x,y,radius,0,2*PI);c.fill();c.stroke()
        const n=[20,15,10,5][ring]
        for(let k=0;k<=n;k++){
          const t=PI*k/n
          c.beginPath();c.moveTo(x+radius*Math.cos(t),y-radius*Math.sin(t))
          c.lineTo(x+(radius-R/4)*Math.cos(t),y-(radius-R/4)*Math.sin(t));c.stroke()
        }
      }
    }
  },
  patch(c,rng){
    const odd=new Map<string,string>()
    for(const [x,y,w,h,color] of [[2,3,4,3,'#7f7f5c'],[10,9,4,2,'#7d8488'],[13,2,2,2,'#c9b4a0'],[6,13,2,1,'#ddd8cd']] as const)
      for(let i=0;i<w;i++)for(let j=0;j<h;j++)odd.set((x+i)+','+(y+j),color)
    c.fillStyle='#66564c';c.fillRect(0,0,512,512)
    for(let i=0;i<16;i++)for(let j=0;j<16;j++){
      const base=odd.get(i+','+j)??(j===7?'#d9d5cb':['#b18c78','#aa8571','#b8937e'][Math.floor(rng()*3)])
      c.fillStyle=base;c.fillRect(i*32+1,j*32+1,30,30)
    }
  },
  clay(c,rng){
    c.fillStyle='#6d5a3a';c.fillRect(0,0,512,512)
    for(let i=0;i<8;i++)for(let j=0;j<8;j++){
      c.fillStyle=['#c09a55','#b48c48','#caa763','#a98243','#bd9650'][Math.floor(rng()*5)]
      c.fillRect(i*64+1,j*64+1,62,62)
    }
  },
  lattice(c,rng){
    c.fillStyle='#7d6c62';c.fillRect(0,0,512,512)
    const size=512/10
    for(let i=0;i<10;i++)for(let j=0;j<10;j++){
      c.fillStyle=i%5===4||j%5===4?['#6f6862','#77706a'][(i+j)%2]:['#c9aca0','#c3a497','#cdb2a6'][Math.floor(rng()*3)]
      c.fillRect(i*size+1,j*size+1,size-2,size-2)
    }
  },
  grille(c){
    c.fillStyle='#3a3a3a';c.fillRect(0,0,512,512);c.fillStyle='#f0f0f0'
    for(let i=0;i<8;i++){c.fillRect(i*64,0,15,512);c.fillRect(0,i*64,512,15)}
  },
  louver(c){
    c.fillStyle='#4a4a4a';c.fillRect(0,0,512,512);c.fillStyle='#d8d8d8'
    for(let i=0;i<12;i++)c.fillRect(i*512/12,0,20,512)
    c.fillStyle='#f4f4f4';c.fillRect(0,0,512,14)
  },
  spot(c,rng){
    c.fillStyle='#8a867e';c.fillRect(0,0,512,512)
    const n=12,size=512/n,black=new Set([15,47,82,113])
    for(let i=0;i<n;i++)for(let j=0;j<n;j++){
      c.fillStyle=black.has(i*n+j)?'#35332f':['#c9c4b8','#c1bbae','#cfcabf','#b9b2a6','#c6b9a9'][Math.floor(rng()*5)]
      c.fillRect(i*size+.7,j*size+.7,size-1.4,size-1.4)
    }
  }
}
/** Surfaces calls this on the first request for one of the patterned floors. */
export function formMaterials(kit:Surfaces,key:string){
  const kind=key.slice(6) as keyof typeof floorPitch
  const map=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(552)
    drawFloor[kind](c,rng)
    for(let n=0;n<4200;n++){
      c.fillStyle=n%2?'#8884':'#5553';c.fillRect(rng()*w,rng()*h,1.6,1.6)
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  kit.set(key,new T.MeshStandardMaterial({map,roughness:kind==='checker'?.28:kind==='fan'?.7:.45}))
}

export type Room={a:number,z:number,f:number,y:number,d:number,wall:number,farWall:number,gap:number,
  aprons:readonly {left:number,right:number,fence:number}[],side:number,single:boolean,mixed?:boolean,
  /** One row of columns stands on the centre line of the island. */
  row?:boolean,ceiling:number,
  /** Colour of the wall behind each apron, for linings that lean inwards. */
  walls:readonly number[],
  /** Lamplight on a ceiling whose colour comes from the station survey. */
  glow:number,  lights?:'line'|'cross'|'panel'|'disc',stairs:readonly [d:number,x:number,width:number],
  /** Holes where flights go on through the slab, instead of the one above
   * the stairs: their reach along the track and the sides of each. */
  openings?:{well:readonly [number,number],spans:readonly (readonly [number,number])[]}}

/** Part of a profile between two offsets, cut on the straight pieces. */
function clip(points:ProfilePoint[],lo:number,hi:number){
  const out:ProfilePoint[]=[]
  for(let i=0;i<points.length;i++){
    const p=points[i],q=points[i+1]
    if(p[0]>=lo&&p[0]<=hi)out.push(p)
    if(!q)break
    const cuts=[lo,hi].filter(x=>(p[0]-x)*(q[0]-x)<0)
    if(q[0]<p[0])cuts.reverse()
    for(const x of cuts){
      const t=(x-p[0])/(q[0]-p[0])
      out.push([x,p[1]+(q[1]-p[1])*t,(p[2]??1)+((q[2]??1)-(p[2]??1))*t])
    }
  }
  return out
}

/** Underside of the ceiling beside the doors, where monitors hang. */
export function edgeCeiling(form:Form|undefined,island:boolean,f:number,y:number){
  if(!form?.ceiling||form.ceiling==='cavern')return y
  if(form.ceiling==='flat'||form.crown||form.bay)return f+form.height
  if(!island||form.ceiling==='cove')return f+form.height+.35
  return f+form.height+(form.ceiling==='scoop'?.32:0)
}

/** Survey photographs were taken under warm lamps. The scene lights the
 * panel again. On 80 photographs red exceeds blue by 14 at the median, on
 * the scene with a quarter of the tint removed by 32. Take three fifths. */
function lit(color:number,glow:number){
  if(glow===1)return color
  const c=new T.Color(color),grey=.2126*c.r+.7152*c.g+.0722*c.b
  return c.lerp(new T.Color(grey,grey,grey),.6).getHex()
}

/** Draws the ceiling and its lights. The caller keeps the slab above. */
export function formCeiling(b:Batch,form:Form,r:Room){
  const {a,z,f,y}=r,aisle=form.height,panel=form.panel??lit(r.ceiling,r.glow),inner=form.inner??panel
  const glow=form.panel===undefined?r.glow:1
  // Suspended panels of 0.6 x 1.2 m. The joints are in the map.
  // Unlit, so the frame of a lamp never darkens the floor beneath it.
  const casing=0x6e6f6d
  const lamps=(fn:(d:number)=>void,step:number)=>{
    for(let d=r.d-Math.floor((r.d-a-1)/step)*step;d<z-1;d+=step)fn(d)
  }
  // Leave the well open where the stairs climb through the ceiling.
  const [foot,sx,width]=r.stairs,well=r.openings?.well??[foot-.3,foot+9.4]
  const holes=[...r.openings?.spans??[[sx-width/2-.1,sx+width/2+.1] as const]].sort((p,q)=>p[0]-q[0])
  const over=(p:number,q:number)=>holes.some(([l,h])=>q>l&&p<h)
  // Polished stone mirrors each row of tubes as one long streak.
  const gloss=(x:number)=>{
    for(const [u,v] of over(x-.5,x+.5)?[[a,well[0]-.5],[well[1]+.5,z]]:[[a,z]])
      if(v-u>1)b.sweep('reflection',u,v,[[x-.55,f+.021,1.9],[x+.55,f+.021,1.9]],0xe2ebff,1.1)
  }
  const inWell=(d:number,x:number,m=.7)=>d>well[0]-m&&d<well[1]+m&&over(x-.2,x+.2)
  const plane=(points:ProfilePoint[],color=panel,key='ceiling-panel',tile:number=finishPitch['ceiling-panel'])=>{
    const span=(u:number,v:number,p:ProfilePoint[])=>{if(p.length>1)b.sweep(key,u,v,color===panel?p.map(([x,h,k])=>[x,h,(k??1)*glow]):p,color,tile,4.2)}
    const xs=points.map(p=>p[0])
    if(!over(Math.min(...xs),Math.max(...xs)))return span(a,z,points)
    span(a,well[0],points);span(well[1],z,points)
    let from=-99
    for(const [l,h] of holes){if(l>from)span(well[0],well[1],clip(points,from,l));from=Math.max(from,h)}
    span(well[0],well[1],clip(points,from,99))
  }
  const seams=(points:ProfilePoint[],step:number)=>{
    // One joint across the panels at every bay, a hand's breadth of shadow.
    for(let d=a+step;d<z;d+=step)if(!points.some(p=>inWell(d,p[0],0)))b.sweep('base',d-.012,d+.012,points.map(([x,h])=>[x,h-.006] as ProfilePoint),0x6f6c66)
  }
  // In the bored halls the wall itself leans in, from above the name boards,
  // and its joints run on into the curve.
  const spring=2.1
  const bore=(back:number,s:number,turn:number,arc:(t:number,k:number)=>ProfilePoint)=>{
    const tone=r.walls[back<r.gap/2?0:1],face=back+s*.011,lining:ProfilePoint[]=[]
    const low:ProfilePoint[]=[[face,f+.1,.75],[face,f+.25,1.07],[face,f+1.55,1.31],[face,f+spring,1.25]]
    for(let i=0;i<=4;i++){const [x,h,k]=arc(turn*i/4,1.25-.04*i);lining.push([x+s*.011,h,k])}
    b.sweep('paint',a,z,low,tone,1,3.2)
    plane(lining,tone,'paint',1)
    const seam=[...low.slice(1),...lining.slice(1)].map(([x,h])=>[x+s*.005,h] as ProfilePoint)
    for(let d=r.d-Math.floor((r.d-a-.3)/1.4)*1.4+.7;d<z;d+=1.4)
      b.sweep('paint',d-.006,d+.006,inWell(d,back,0)&&over(back-1,back+1)?seam.slice(0,3):seam,0x6d6b67)
  }
  if(form.ceiling==='cavern'){
    const mid=r.gap/2,half=(r.farWall-r.wall)/2,arch:ProfilePoint[]=[],rise=y+.1-f-spring,turn=Math.asin(.95/rise)
    const at=(t:number,k:number):ProfilePoint=>[mid-half*Math.cos(t),f+spring+rise*Math.sin(t),k]
    bore(r.wall,1,turn,at);bore(r.farWall,-1,turn,(t,k)=>at(PI-t,k))
    for(let i=0;i<=16;i++){const t=turn+(PI-2*turn)*i/16;arch.push(at(t,.72+.3*Math.sin(t)))}
    plane(arch,panel,'base',1);seams(arch,5.6)
    // Bent tube masts stand on a kerb between the tracks and reach over both.
    b.sweep('cement',a,z,[[mid-.3,-.4],[mid-.3,.12],[mid+.3,.12],[mid+.3,-.4]],0x8f8f8b,2)
    lamps(d=>{
      b.pole('steel',d,mid,2.36,.075,4.5,0x7c7f80)
      b.pole('steel',d,mid,.16,.16,.08,0x6d7071)
      for(const o of [-1,1]){
        const p=(t:number)=>b.coord(d,mid+o*.62*(1-Math.cos(t)),4.6+.62*Math.sin(t))
        for(let i=0;i<3;i++)b.rod('steel',p(PI/6*i),p(PI/6*(i+1)),.055,0x7c7f80)
        b.rod('steel',b.coord(d,mid+o*.62,5.22),b.coord(d,mid+o*(mid-.1),5.22),.055,0x7c7f80)
      }
    },5.6)
    // Twin lamps follow both platform edges.
    for(const {left,right} of r.aprons){
      const edge=(left+right)/2<mid?right-.55:left+.55
      lamps(d=>{b.box('steel',d,edge,f+4.02,.34,.1,2.7,0x8a8d8e);b.box('lamp',d,edge,f+3.955,.27,.03,2.6,0xe8f0ff)},2.8)
    }
    return
  }
  // The grids lie just under the panels and stop at the stair well.
  const grille=(d0:number,d1:number,x0:number,x1:number,h:number)=>{
    const [p,q]=[Math.min(x0,x1),Math.max(x0,x1)],cut=over(p,q)
    const key=form.grilleAt==='all'?'panel-louver':'panel-grille'
    for(const [u,v] of cut?[[d0,Math.min(d1,well[0])],[Math.max(d0,well[1]),d1]]:[[d0,d1]])
      if(v-u>.6)b.sweep(key,u,v,[[p,h],[q,h]],form.grille,1.2,4.2)
  }
  for(const {left,right,fence} of r.aprons){
    const mid=(left+right)/2,w=right-left,centre=r.mixed?fence===0:r.side>0&&!r.single
    // The nearer end of a side platform faces its own track.
    const s=(r.single?mid<0:mid<r.gap/2)?1:-1,edge=s>0?right:left,back=s>0?left:right
    const slats=(x:number,h:number)=>{
      b.sweep('lamp',a,z,[[x-.16,h],[x-.16,h+.09],[x+.16,h+.09],[x+.16,h]],0x4c4d4d)
      lamps(d=>b.box('lamp',d,x,h+.01,.21,.045,2.66,0xe8f0ff),2.8)
    }
    if(form.ceiling==='flat'){
      const h=f+aisle,p:ProfilePoint[]=[[left+.05,h],[right-.05,h]]
      if(!centre)p[s>0?0:1][0]=back
      // At Misa the middle of the ceiling rises between two curved, lit lips.
      const tray=form.tray&&!centre?[back+s*2.25,edge-s*1.75]:undefined
      if(tray){
        const [t,q]=tray,rise=.42,run=.34
        plane([[back,h],[t,h]]);plane([[q,h],[edge-s*.05,h]]);plane([[t+s*run,h+rise],[q-s*run,h+rise]])
        for(const [x,o] of [[t,s],[q,-s]] as const){
          const lip:ProfilePoint[]=[]
          for(let i=0;i<=5;i++){const u=PI/2*i/5;lip.push([x+o*run*(1-Math.cos(u)),h+rise*Math.sin(u),.95-.35*Math.sin(u)])}
          b.sweep('strip',a,z,lip,0xe6e9ee,1,4.2)
        }
      }else plane(p)
      // Long boards beside each other along the platform, open at the joints.
      if(form.slots){
        const [u,v]=[Math.min(p[0][0],p[1][0]),Math.max(p[0][0],p[1][0])],n=Math.round((v-u)/form.slots)
        for(let i=1;i<n;i++){const x=u+(v-u)*i/n;plane([[x-.013,h-.006],[x+.013,h-.006]],0x3c3d3a,'base',1)}
      }
      for(const x of centre?[left+.05,right-.05]:[edge-s*.05])
        b.sweep('base',a,z,[[x,y+.2,.7],[x,h,.95]],panel,1,4.2)
      if(form.tube!==false)for(const x of centre?[left+.62,right-.62]:[edge-s*.62])slats(x,h-.12)
      // Fixtures over the walkway, clear of the columns and stairs.
      if(form.grille!==undefined){
        const back1=centre?mid-1.2:back+s*.12,reach=form.grilleAt==='patch'?2.3:1.5
        if(form.grilleAt==='all')grille(a+.2,z-.2,centre?left+.95:back,centre?right-.95:edge-s*.95,h-.012)
        else for(let d=r.d-Math.floor((r.d-a-4)/12.4)*12.4;d<z-3;d+=12.4){
          const raft=form.grilleAt==='raft',x0=raft&&!centre?back+s*.6:back1,x1=centre?mid+1.2:x0+s*reach,low=raft?h-.24:h-.012
          grille(d-1.8,d+1.8,x0,x1,low)
          if(!raft||inWell(d,(x0+x1)/2,2))continue
          for(const x of [x0,x1])b.box('paint',d,x,low+.05,.03,.12,3.6,form.grille)
          for(const o of [-1.8,1.8])b.box('paint',d+o,(x0+x1)/2,low+.05,Math.abs(x1-x0),.12,.03,form.grille)
        }
      }
      // An exposed duct runs along the top of the tiled wall.
      if(form.conduit&&!centre){
        const x=back+s*.17,arc:ProfilePoint[]=[]
        for(let i=0;i<=8;i++)arc.push([x+.1*Math.cos(PI/4*i),h-.16+.1*Math.sin(PI/4*i)])
        b.sweep('steel',a+.4,z-.4,arc,0xc3c0b8,1,8)
        lamps(d=>b.box('steel',d,x,h-.12,.24,.2,.05,0x8f8c86),5.6)
      }
      // Round downlights along the doors, between the long tubes.
      if(form.spots)lamps(d=>{b.pole('lamp',d+1.4,edge-s*1.5,h-.008,.13,.03,casing);b.pole('lamp',d+1.4,edge-s*1.5,h-.022,.11,.025,0xf2f4f4)},2.8)
      const kind=r.lights??'line',rows=form.core!==undefined?[left+w*.25,right-w*.25]:centre?r.row?[left+w*.3,right-w*.3]:[left+w*.33,mid,right-w*.33]:tray?[back+s*.95,edge-s*.85]:[back+s*w*.38]
      for(const x of rows)gloss(x)
      for(const x of rows)lamps(d=>{
        if(inWell(d,x))return
        if(kind==='disc'){b.pole('lamp',d,x,h-.008,.18,.03,casing);b.pole('lamp',d,x,h-.022,.15,.025,0xe8f0ff)}
        else{
          const [u,v]=kind==='panel'?[.58,.58]:kind==='cross'?[1.24,.2]:[.2,1.24]
          b.box('lamp',d,x,h-.02,u+.09,.05,v+.09,casing);b.box('lamp',d,x,h-.036,u,.03,v,0xe8f0ff)
        }
      },form.lampStep??2.8)
      continue
    }
    if(form.ceiling==='beams'){
      // Cross beams with a tube on their underside. Shallow arches of long
      // panels span between them, from the doors to the row of columns.
      const far=centre?back+s*.05:back+s*w*.5,near=edge-s*.05,h=f+aisle,half=(near-far)/2,points:ProfilePoint[]=[]
      for(let i=0;i<=10;i++){const u=i/5-1;points.push([far+half*(u+1),h+.34+.62*(1-u*u),.72+.2*(1-u*u)])}
      plane(points)
      // Joints run along the platform, one for each strip of the arch.
      for(const i of [2,4,6,8]){const [x,y1]=points[i];plane([[x-.012,y1-.008],[x+.012,y1-.008]],0x6f6c66,'base',1)}
      if(!centre){
        plane([[back,h],[far,h]]);b.sweep('base',a,z,[[far,h,.7],[far,h+.36,.8]],panel,1,4.2)
      }
      b.sweep('base',a,z,[[near,y+.2,.7],[near,h+.34,.9]],panel,1,4.2)
      slats(edge-s*.62,h-.06)
      lamps(d=>{
        const x=far+half
        if(inWell(d,x,.9))return
        b.box('base',d,x,h+.22,Math.abs(2*half),.46,.34,inner)
        b.box('steel',d,x,h-.03,Math.abs(1.36*half),.05,.2,0xb5b1a8);b.box('lamp',d,x,h-.062,Math.abs(1.34*half),.03,.13,0xf2f3ea)
      },2.8)
      continue
    }
    if(!centre||form.ceiling==='cove'){
      if(form.crown&&!centre){
        // One barrel over the whole platform, from the foot of the wall lining
        // to the head of the doors. Its crown lies midway.
        const h=f+aisle,axis=(back+edge-s*.05)/2,half=Math.abs(axis-back),rise=Math.min(aisle+form.crown,y-f-.12)-spring
        const end=Math.asin((aisle-spring)/rise),far=half/Math.cos(end),turn=Math.asin(.8/rise),points:ProfilePoint[]=[]
        const arc=(t:number,k:number):ProfilePoint=>[axis-s*half*Math.cos(t),f+spring+rise*Math.sin(t),k]
        const over=(x:number)=>{const u=Math.min(1,Math.abs(x-axis)/((x-axis)*s>0?far:half));return f+spring+rise*Math.sqrt(1-u*u)}
        bore(back,s,turn,arc)
        for(let i=0;i<=9;i++){const t=turn+((PI/2)-turn)*i/9;points.push(arc(t,.8+.22*Math.sin(t)))}
        for(let i=1;i<=9;i++){const t=(PI/2)-((PI/2)-end)*i/9;points.push([axis+s*far*Math.cos(t),f+spring+rise*Math.sin(t),.8+.22*Math.sin(t)])}
        plane(points);seams(points,2.4)
        b.sweep('base',a,z,[[edge-s*.05,h],[edge-s*.05,y+.2]],panel,1,4.2)
        slats(edge-s*.62,over(edge-s*.62)-.12);gloss(axis)
        lamps(d=>{if(inWell(d,axis))return;b.box('lamp',d,axis,over(axis)-.05,.36,.08,1.34,casing);b.box('lamp',d,axis,over(axis)-.105,.28,.03,1.24,0xe8f0ff)},2.8)
        continue
      }
      if(form.bay&&!centre){
        // The lining rolls over into a low strip with a row of lamps. Between
        // it and the strip along the doors the middle rises, washed by tubes
        // hidden behind both lips.
        const h=f+aisle,rise=aisle-spring,turn=Math.asin(.8/rise),roll=1.2,points:ProfilePoint[]=[]
        const arc=(t:number,k:number):ProfilePoint=>[back+s*roll*(1-Math.cos(t)),f+spring+rise*Math.sin(t),k]
        const near=back+s*1.95,far=edge-s*1.35,axis=(near+far)/2,half=Math.abs(far-near)/2,vault:ProfilePoint[]=[]
        bore(back,s,turn,arc)
        for(let i=0;i<=5;i++)points.push(arc(turn+((PI/2)-turn)*i/5,.94+.012*i))
        points.push([near,h]);plane(points);plane([[far,h],[edge-s*.05,h]])
        for(const [x,o] of [[near,s],[far,-s]] as const){
          b.sweep('steel',a,z,[[x,h,.95],[x+o*.03,h-.05],[x+o*.24,h-.03],[x+o*.24,h+.1]],0xc9c6bd)
          b.sweep('strip',a,z,[[x+o*.04,h+.1],[x+o*.2,h+.1]],0xfff6e2)
        }
        for(let i=0;i<=14;i++){const u=i/7-1;vault.push([axis+u*half,h+.08+form.bay*Math.sqrt(1-u*u),.92+.5*u*u])}
        plane(vault,inner);seams(vault,2.4)
        b.sweep('base',a,z,[[edge-s*.05,h],[edge-s*.05,y+.2]],panel,1,4.2)
        slats(edge-s*.62,h-.12);gloss(axis)
        for(const [x,g] of [[axis,h+.04+form.bay],[near-s*.36,h-.02]])
          lamps(d=>{if(!inWell(d,x))b.box('lamp',d,x,g,.24,.03,1.3,0xe8f0ff)},2.8)
        continue
      }
      // The rear wall turns into the ceiling in a quarter ellipse.
      const lean=centre?undefined:form.lean,reach=form.reach??Math.min(lean??2.6,lean?w*.8:w*.5),points:ProfilePoint[]=[]
      const base=lean?spring:2.75,rise=aisle+.35-base,top=f+aisle+.35
      const turn=lean?Math.asin(.8/rise):0
      const arc=(t:number,k:number):ProfilePoint=>[back+s*reach*(1-Math.cos(t)),f+base+rise*Math.sin(t),k]
      if(lean)bore(back,s,turn,arc)
      for(let i=0;i<=10;i++){
        const t=turn+(PI/2-turn)*i/10
        points.push(arc(t,.78+.24*Math.sin(t)))
      }
      points.push([edge-s*.05,top])
      plane(points)
      b.sweep('base',a,z,[[edge-s*.05,top],[edge-s*.05,y+.2]],panel,1,4.2)
      slats(edge-s*.62,top-.12)
      const over=Math.min(reach,Math.max(2.6,w*.52))
      gloss(back+s*(form.reach===undefined?over:Math.max(w*.5,reach+.4)))
      // A tight curve leaves room for square panels over the walkway.
      if(form.reach!==undefined)lamps(d=>{
        const x=back+s*Math.max(w*.5,reach+.4)
        if(!inWell(d,x))b.box('lamp',d,x,f+aisle+.335,.58,.03,.58,0xe8f0ff)
      },2.8)
      else{
        // The row hangs over the middle of the walkway, on a wide curve too.
        const x=back+s*over,h=f+base+rise*Math.sqrt(1-(1-over/reach)**2)
        lamps(d=>{if(inWell(d,x))return;b.box('lamp',d,x,h-.04,.36,.08,1.34,casing);b.box('lamp',d,x,h-.095,.28,.03,1.24,0xe8f0ff)},2.8)
      }
      continue
    }
    if(form.ceiling==='vault'&&r.row){
      // A shallow vault over each aisle. Both rest on a beam along the columns.
      const h=f+aisle,top=form.rise??.6
      plane([[mid-.85,h+.3,.8],[mid-.78,h,.9],[mid+.78,h,.9],[mid+.85,h+.3,.8]])
      for(const o of [-1,1]){
        const e=o<0?left:right,foot=e-o*1.05,near=mid+o*.83,half=Math.abs(foot-near)/2,centre=(foot+near)/2,points:ProfilePoint[]=[]
        b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,h,.9]],panel,1,4.2)
        plane([[e-o*.05,h],[foot,h],[foot,h+.06]])
        slats(e-o*.62,h-.12)
        for(let i=0;i<=10;i++){const u=i/5-1;points.push([centre+u*half,h+.05+top*Math.sqrt(1-u*u*.98),.8+.22*(1-u*u)])}
        plane(points,inner)
        lamps(d=>{if(!inWell(d,centre))b.box('lamp',d,centre,h+top-.02,.24,.03,1.3,0xe8f0ff)},2.8)
      }
      continue
    }
    // Islands keep a low flat ceiling beside both rows of doors. It reaches
    // past the columns, 2.5 m from the edge, so none stands in the raised bay.
    const strip=form.ceiling==='scoop'?Math.min(2.7,w*.31):Math.min(3.06,w*.355),l=left+strip,q=right-strip,h=f+aisle
    for(const o of [-1,1]){
      const e=o<0?left:right,i=o<0?l:q,top=form.ceiling==='scoop'?h+.32:h
      b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,top,.9]],panel,1,4.2)
      if(form.ceiling!=='scoop')plane([[e-o*.05,h],[i,h]],form.ceiling==='raised'?0xd3d1cb:panel)
      slats(e-o*.62,top-.12)
    }
    if(form.ceiling==='gable'){
      const rise=form.rise??Math.min(1.2,(q-l)*.42)
      for(const o of [-1,1]){
        const e=o<0?l:q,p:ProfilePoint[]=[[e,h,.6],[e,h+.22,.82],[mid,h+.22+rise,1.05]]
        plane(p,inner)
        if(form.rise===undefined)b.sweep('steel',a,z,[[e-o*.28,h+.02],[e-o*.05,h-.03],[e,h+.06]],0xc2c5c3)
        // Tubes climb the slope, end to end, between the ribs.
        // A shallow gable has one row along its foot instead.
        if(form.rise!==undefined)lamps(d=>b.box('lamp',d,e+o*.3,h-.012,.16,.03,1.36,0xe8f0ff),1.4)
        else lamps(d=>{
          for(const [u,v] of [[.12,.45],[.53,.86]]){
            const at=(t:number)=>b.coord(d+1.4,e+(mid-e)*t,h+.22+rise*t-.07)
            b.rod('lamp',at(u),at(v),.03,0xeef2ff,.17)
          }
        },2.8)
      }
      if(form.rise===undefined)b.sweep('steel',a,z,[[mid-.16,h+rise+.13],[mid,h+rise+.04],[mid+.16,h+rise+.13]],0xd6d7d3)
    }else if(form.ceiling==='raised'||form.ceiling==='vault'){
      const vault=form.ceiling==='vault',half=(q-l)/2,flat=vault?0:half*.34,top=form.rise??Math.min(1.35,half*.92),points:ProfilePoint[]=[]
      // Hidden tubes behind the lip wash the curve from below.
      for(const o of [-1,1]){
        const e=o<0?l:q
        // A shallow vault without hidden tubes only has a slim trim.
        if(form.rise!==undefined)b.sweep('base',a,z,[[e+o*.06,h-.004,1.02],[e-o*.03,h-.03,1.02],[e-o*.03,h+.06,1.02]],panel,1,4.2)
        else b.sweep('steel',a,z,[[e,h,.9],[e-o*.02,h-.09],[e-o*.34,h-.05],[e-o*.34,h+.14]],vault?0x8b8a86:0xb1ada4)
        if(form.rise===undefined)b.sweep('strip',a,z,[[e-o*.12,h+.12],[e-o*.3,h+.12]],vault?0xfff1d6:0xffe58c)
      }
      for(let i=0;i<=16;i++){
        const u=i/8-1,x=Math.abs(u),reach=x*half
        const rise=reach<=flat?1:Math.sqrt(Math.max(0,1-((reach-flat)/(half-flat))**2))
        points.push([mid+u*half,h+.05+top*rise,vault?.75+.55*x:.95+.75*x])
      }
      plane(points,inner)
      if(vault)lamps(d=>{for(const x of [(left+l)/2+.5,(right+q)/2-.5])b.box('lamp',d,x,h-.012,.24,.03,1.22,0xe8f0ff)},2.8)
      else lamps(d=>{
        for(const x of [left+1.5,l-.38,q+.38,right-1.5]){
          b.pole('lamp',d,x,h-.008,.13,.03,casing);b.pole('lamp',d,x,h-.02,.1,.025,0xfff8ea)
        }
        for(const x of [mid-.42,mid+.42])b.pole('lamp',d+1.4,x,h+top+.035,.07,.025,0xfff3cf)
      },2.8)
      if(form.lamps==='cone')for(let d=r.d-Math.floor((r.d-a-6)/16.8)*16.8+8.4;d<z-3;d+=16.8)shade(b,d,mid,h+.02)
    }else{
      // The middle soffit hangs lower and rolls up into the aisles.
      const low=h-.12,points:ProfilePoint[]=[[left+.05,h+.32]]
      for(const o of [-1,1]){
        const curve:ProfilePoint[]=[]
        for(let i=0;i<=8;i++){
          const t=PI/2*i/8,e=o<0?l:q
          curve.push([e+o*(1.05*Math.cos(t)),low+.44*(1-Math.sin(t)),1.05-.35*Math.sin(t)])
        }
        points.push(...(o<0?curve:curve.reverse()))
      }
      points.push([right-.05,h+.32])
      plane(points)
      for(const x of r.row?[l+.3,q-.3]:[mid])lamps(d=>b.box('lamp',d,x,low-.015,.24,.03,1.5,0xe8f0ff),2.8)
    }
  }
}

/** Large cone hung in the raised bay, matt grey outside, crimson inside. */
function shade(b:Batch,d:number,x:number,y:number){
  const n=24,top=y+1.02
  const at=(t:number,r:number,h:number)=>b.coord(d+r*Math.cos(t),x+r*Math.sin(t),h)
  for(let i=0;i<n;i++){
    const t=2*PI*i/n,u=2*PI*(i+1)/n,g=.55+.12*Math.cos(t-1)
    b.quad('base',at(t,.98,y),at(u,.98,y),at(u,.5,top),at(t,.5,top),new T.Color(g,g*.95,g*.86))
    b.quad('light',at(t,.9,y+.03),at(u,.9,y+.03),at(u,.3,y+.32),at(t,.3,y+.32),0xb3243c)
    b.quad('base',at(t,.98,y),at(u,.98,y),at(u,.9,y+.03),at(t,.9,y+.03),0xd8d3c6)
  }
  b.pole('lamp',d,x,y+.3,.3,.04,0xffd9c8)
  b.pole('steel',d,x,top+.2,.02,.4,0x8a8c8b)
}

/** Stone base along the wall, up to a handrail. Name boards sit above it. */
export function formDado(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number){
  // Tiles above the line-coloured band can differ from those below it.
  if(form.upper!==undefined)b.sweep('wall-square',a,z,[[x+s*.006,2.77],[x+s*.006,f+form.height+.4]],form.upper,finishPitch['wall-square'],1.6)
  if(form.ribs!==undefined)ribbedWall(b,a,z,x,s,f,form.height,form.ribs)
  if(form.dado===undefined)return
  const h=f+form.dadoHeight
  b.sweep(form.dadoStone?'wall-marble':'wall-granite',a,z,[[x+s*.016,f+.1],[x+s*.016,h]],form.dado,form.dadoStone?1.2:1.6)
  b.sweep('steel',a,z,[[x+s*.012,h],[x+s*.045,h+.012],[x+s*.012,h+.03]],0x8d9091)
}

/** Patterned stones or two bands of coloured stone, laid over the paving. */
export function formFloor(b:Batch,form:Form,a:number,z:number,left:number,right:number,f:number,inset:[number,number]){
  if(form.stripe!==undefined)for(const t of [.36,.66]){
    const x=left+(right-left)*t
    b.sweep('paving',a,z,[[x-.2,f+.004],[x+.2,f+.004]],form.stripe,finishPitch.paving,1.55)
  }
  // One dark course beside the columns, along each row of doors.
  if(form.course!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(!wall)b.sweep('paving',a,z,[[x+s*1.48,f+.004],[x+s*1.84,f+.004]],form.course,finishPitch.paving,1.55)
  // Guiding slabs for the blind, offset from the middle of the platform. On a
  // platform with a wall the offset runs towards the wall. Older stations
  // keep pale slabs instead of yellow ones.
  for(const at of form.trail??[]){
    const x=(left+right)/2+(inset[0]<1?-at:at),half=(form.trailWidth??.3)/2,line=[[x-half,f+.009],[x+half,f+.009]] as ProfilePoint[]
    if(form.trailTone===undefined)b.sweep('ribs',a,z,line,agedYellow,.3)
    else if(form.trailWidth)b.sweep('paving',a,z,line,form.trailTone,finishPitch.paving,1.55)
    else b.sweep('base',a,z,line,form.trailTone)
  }
  // Short bars of coloured stone in two staggered rows.
  if(form.bars!==undefined)for(let d=a+2,i=0;d<z-1;d+=2.4,i++){
    const x=left+(right-left)*(i%2?.36:.66)
    b.sweep('paving',d-.2,d+.2,[[x-.6,f+.004],[x+.6,f+.004]],form.bars,finishPitch.paving,1.55)
  }
  const lo=left+inset[0],hi=right-inset[1]
  // Dark stone courses across the platform on the later extensions.
  // At Misa they come in pairs.
  const across=(form.crossWidth??.3)/2
  if(form.cross!==undefined)for(let d=a+4.2;d<z-1;d+=form.crossStep??8.4)for(const o of form.crossGap?[0,form.crossGap]:[0])
    b.sweep('paving',d+o-across,d+o+across,[[lo,f+.007],[hi,f+.007]],form.cross,finishPitch.paving,1.55)
  // One course beside each row of doors, tied by a course between the columns.
  if(form.doorLines!==undefined){
    const w=(form.doorLineWidth??.4)/2
    for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
      if(!wall)b.sweep('paving',a,z,[[x+s*2.3-w,f+.005],[x+s*2.3+w,f+.005]],form.doorLines,finishPitch.paving,1.55)
    const c=(a+z)/2
    for(let d=c+3.1-Math.floor((c+2.1-a)/6.2)*6.2;d<z-1;d+=6.2)
      b.sweep('paving',d-w,d+w,[[lo,f+.007],[hi,f+.007]],form.doorLines,finishPitch.paving,1.55)
  }
  // Single dark stones, in two staggered rows along the walkway.
  if(form.dots!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(!wall)for(let d=a+1.6,i=0;d<z-1;d+=1.6,i++){
      const at=x+s*(i%2?2.6:2.2)
      b.sweep('paving',d-.15,d+.15,[[at-.15,f+.005],[at+.15,f+.005]],form.dots,finishPitch.paving,1.55)
    }
  // Two rows of alternating dark stones along the wall.
  if(form.chequer!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(wall)for(let d=a+.4,i=0;d<z-.8;d+=.4,i++){
      const at=x+s*(i%2?.6:.2)
      b.sweep('paving',d,d+.4,[[at-.2,f+.005],[at+.2,f+.005]],form.chequer,finishPitch.paving,1.55)
    }
  if(form.floor==='marble')b.sweep('wall-marble',a,z,[[lo,f+.006],[(left+right)/2,f+.006,1.1],[hi,f+.006]],0xd8d2cb,finishPitch['wall-marble'],1.55)
  if(form.floor==='grid'){
    // Black stone lines frame squares of pale paving, one and a half stones wide.
    const dark=0x2f2c2c,step=2.4,w=.15,n=Math.max(1,Math.round((hi-lo)/step))
    for(let i=0;i<=n;i++){
      const x=Math.min(hi-w,Math.max(lo+w,lo+(hi-lo)*i/n))
      b.sweep('paving',a,z,[[x-w,f+.005],[x+w,f+.005]],dark,finishPitch.paving,1.55)
    }
    for(let d=a+step;d<z;d+=step)b.sweep('paving',d-w,d+w,[[lo,f+.007],[hi,f+.007]],dark,finishPitch.paving,1.55)
  }
  if(form.floor&&form.floor!=='marble'&&form.floor!=='grid')b.sweep('floor-'+form.floor,a,z,[[left+inset[0],f+.006],[(left+right)/2,f+.006,1.1],[right-inset[1],f+.006]],0xffffff,floorPitch[form.floor],1.55)
}

/** Wall across the tracks from an island: coloured foot, joints of the
 * panels, and the lining that leans over the track above the name band. */
export function formOuter(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number,y:number,tile:number){
  if(form.skirt!==undefined)b.sweep('base',a,z,[[x+s*.006,-.36,.5],[x+s*.006,.3],[x+s*.006,f+.72]],form.skirt,1,1.6)
  if(!form.outer)return
  const face=x+s*.009,joint=0x4e4d4a
  if(form.outer==='lines'){
    for(let h=.45;h<y-.2;h+=.32)if(h<3.2||h>3.55)b.sweep('base',a,z,[[face,h],[face,h+.014]],joint,1,8)
    return
  }
  const spring=3.72,line:ProfilePoint[]=[[face,.3],[face,3.26]],top:ProfilePoint[]=[]
  if(form.outer==='curve'){
    for(let i=0;i<=5;i++){
      const t=PI/2*i/5
      top.push([x+s*(.004+.95*(1-Math.cos(t))),spring+(y-spring)*Math.sin(t),.62-.24*Math.sin(t)])
    }
    b.sweep('base',a,z,top,form.outerTop??tile,1,4.2)
  }else top.push([x,spring],[x,y])
  for(let d=a+1.2;d<z;d+=1.4){
    b.sweep('base',d-.007,d+.007,line,joint)
    b.sweep('base',d-.007,d+.007,top.map(([u,h])=>[u+s*.006,h] as ProfilePoint),0x2f2e2c)
  }
}

/** Columns standing between the two tracks, slimmer than the real ones
 * because the modelled tracks are only 3.86 m apart. */
export function formPiers(b:Batch,form:Form,a:number,z:number,d:number,gap:number,top:number){
  if(form.pier===undefined)return
  const pitch=form.pierShape?6.3:5.6,x=gap/2,h=top+.42
  b.sweep('cement',a,z,[[x-.24,-.41],[x-.24,-.2],[x+.24,-.2],[x+.24,-.41]],0x7c7b77,2)
  for(let u=d+pitch/2-Math.floor((d+pitch/2-a-1)/pitch)*pitch;u<z-1;u+=pitch){
    if(form.pierShape)b.pole('base',u,x,top-h/2,.17,h,form.pier)
    else b.box('base',u,x,top-h/2,.34,h,.66,form.pier)
    b.box('base',u,x,.02,.352,.44,form.pierShape?.352:.672,0x34332f)
    if(form.pierLow!==undefined)b.box('base',u,x,.72,.348,.96,.668,form.pierLow)
  }
}

/** Wall between the two tracks where each platform has a hall of its own.
 * Panels with pilasters, thin enough to clear both trains. */
export function formBetween(b:Batch,form:Form,a:number,z:number,d:number,gap:number,top:number){
  if(form.between===undefined)return
  const x=gap/2,tone=form.between,joint=0x4b5050
  for(const s of [-1,1]){
    const face=x+s*.13,near=x+s*.136
    b.sweep('base',a,z,[[face,-.41,.5],[face,.25,.7]],0x3a3d3e,1,1.6)
    b.sweep('base',a,z,[[face,.25,.7],[face,2.4,1],[face,3.55,.9],[face,top+.42,.5]],tone,1,3.2)
    for(const y of [1.45,3.55])b.sweep('base',a,z,[[near,y],[near,y+.016]],joint,1,8)
    for(let u=d-Math.floor((d-a-1)/1.2)*1.2;u<z;u+=1.2)b.sweep('base',u-.006,u+.006,[[near,.25],[near,top]],joint)
  }
  for(let u=d+3-Math.floor((d+2-a)/6)*6;u<z-1;u+=6)b.box('base',u,x,(top-.03)/2,.34,top+.79,.5,tone)
}
