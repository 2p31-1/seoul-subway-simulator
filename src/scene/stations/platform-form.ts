import * as T from 'three'
import {type Batch,PI,type ProfilePoint,random} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import {finishPitch} from '../platform-finish.ts'
import {coreCeiling} from './stone-core.ts'
import rows from '../../seoul/platform-form.json' with {type:'json'}

// Ceilings, floors and wall bases that set a station apart from the shared
// flat room. Heights are above the platform, estimated from photographs
// against 2.1 m screen-door leaves. Sources in docs/seoul-platform-form.md.
export type Ceiling='flat'|'gable'|'raised'|'vault'|'scoop'|'cove'|'cavern'|'core'
export type Floor='checker'|'fan'|'octagon'|'patch'|'rosette'|'squares'
type Row={route:string,ids:string[],ceiling?:Ceiling,panel?:string,inner?:string,floor?:Floor,dado?:string,dadoHeight?:number,lamps?:'cone',height?:number,stripe?:string,upper?:string,skirt?:string,pier?:string,pierLow?:string,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:string,band?:string,groove?:string,coping?:string,slats?:string,boards?:boolean,bright?:number,patches?:[string,string],baffle?:number,ribs?:string,spine?:string,lining?:'bow',width?:number,row?:number,pierWall?:string,bosses?:boolean,trough?:string}
export type Form=Readonly<{ceiling?:Ceiling,panel?:number,inner?:number,floor?:Floor,dado?:number,dadoHeight:number,lamps?:'cone',height:number,stripe?:number,upper?:number,skirt?:number,pier?:number,pierLow?:number,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:number,band?:number,
  /** Colour of the open joints that run along a flat ceiling. */
  groove?:number,
  /** Second colour of the arched panels of a vault. */
  ribs?:number,
  /** Panels that slope from the ceiling down to the heads of the columns. */
  spine?:number,
  /** Wall panels that swell out like the side of a tube. */
  lining?:'bow',
  /** Broad side platforms: depth to the wall and to the columns, from the edge. */
  width?:number,row?:number,
  /** Light that a bright floor returns to a flat ceiling, as a factor. */
  bright?:number,
  /** A flat ceiling of narrow boards laid across the platform. */
  boards?:boolean,
  /** A flat ceiling of pressed panels, each with a round boss. */
  bosses?:boolean,
  /** Coloured trough with lamps in the ceiling along the rear wall. */
  trough?:number,
  /** Dark slats across the ceiling along the wall of a side platform. */
  slats?:number,
  /** Sloping panels between the screen doors and the ceiling of an island. */
  coping?:number,
  /** Coloured ceiling panels: across the aisles and over the columns. */
  patches?:readonly [number,number],
  /** Low panels that close the gaps between the piers. */
  pierWall?:number,
  /** Direction of the platform whose ceiling is open between long slats. */
  baffle?:number}>
const hex=(s?:string)=>s===undefined?undefined:parseInt(s.slice(1),16)
const merged=new Map<string,Row>()
for(const r of rows as Row[])for(const id of r.ids)merged.set(r.route+'/'+id,{...merged.get(r.route+'/'+id),...r})
const forms=new Map<string,Form>()
for(const [key,r] of merged)forms.set(key,{
  ceiling:r.ceiling,panel:hex(r.panel),inner:hex(r.inner),floor:r.floor,dado:hex(r.dado),dadoHeight:r.dadoHeight??1.1,lamps:r.lamps,height:r.height??3.3,
  stripe:hex(r.stripe),upper:hex(r.upper),
  skirt:hex(r.skirt),pier:hex(r.pier),pierLow:hex(r.pierLow),pierShape:r.pierShape,outer:r.outer,outerTop:hex(r.outerTop),band:hex(r.band),groove:hex(r.groove),coping:hex(r.coping),slats:hex(r.slats),boards:r.boards,bosses:r.bosses,trough:hex(r.trough),bright:r.bright,patches:r.patches&&[hex(r.patches[0])!,hex(r.patches[1])!],baffle:r.baffle,ribs:hex(r.ribs),spine:hex(r.spine),lining:r.lining,width:r.width,row:r.row,pierWall:hex(r.pierWall)
})
/** Branch trains to Macheon share the platforms of Line 5. */
export function platformForm(route:string,id:string){return forms.get(route.replace(/^K5M$/,'K5')+'/'+id)}

/** Repeat of each floor pattern in metres: 0.4 m black and white stones,
 * fans of small setts 0.6 m across, 0.3 m clay tiles with odd patches,
 * rings of setts 1.4 m across, 0.4 m stones in two greys. Nested octagons
 * of brown lines, each across four 0.4 m tiles, take the colour laid. */
export const floorPitch={checker:1.6,fan:1.2,octagon:1.6,patch:4.8,rosette:2.8,squares:1.6} as const
export const formKeys=['floor-checker','floor-fan','floor-octagon','floor-patch','floor-rosette','floor-squares']
const drawFloor:Record<Floor,(c:CanvasRenderingContext2D,rng:()=>number)=>void>={
  checker(c){
    c.fillStyle='#77746f';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=(i+j)%2?'#26262a':'#eeeeea';c.fillRect(i*128+1,j*128+1,126,126)
    }
  },
  squares(c){
    c.fillStyle='#807d78';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=(i+j)%2?'#8f8c87':'#d3d0ca';c.fillRect(i*128+1,j*128+1,126,126)
    }
  },
  fan(c){
    const R=128,tones=['#a98d89','#b29791','#9f8582','#ad8f88']
    c.lineWidth=2;c.strokeStyle='#75615e'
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
  octagon(c,rng){
    c.fillStyle='#75716a';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      const v=Math.round(222+rng()*20)
      c.fillStyle=`rgb(${v},${v},${v})`;c.fillRect(i*128+1.5,j*128+1.5,125,125)
    }
    c.strokeStyle='#8a7d70';c.lineWidth=3
    for(let i=0;i<2;i++)for(let j=0;j<2;j++)for(const r of [28,40,72,83,94,118]){
      c.beginPath()
      for(let k=0;k<8;k++){
        const t=PI/4*(k+.5),x=i*256+128+r*Math.cos(t),y=j*256+128+r*Math.sin(t)
        if(k)c.lineTo(x,y);else c.moveTo(x,y)
      }
      c.closePath();c.stroke()
    }
  },
  rosette(c){
    const R=128,tones=['#b5aea4','#a9a298','#bdb6ad','#a29b92']
    c.lineWidth=3;c.strokeStyle='#5f5b56'
    // Whole circles set close together, each over the edge of the last row.
    for(let row=-2;row<7;row++)for(let col=-1;col<3;col++){
      const x=col*2*R+(row&1?R:0),y=row*R
      for(let ring=0;ring<5;ring++){
        const radius=R*(5-ring)/5,n=[24,20,15,9,5][ring]
        for(let k=0;k<n;k++){
          const t=2*PI*(k+ring*.4)/n
          c.fillStyle=tones[(k*3+ring+(row&3)+(col&1))%4]
          c.beginPath();c.moveTo(x,y);c.arc(x,y,radius,t,t+2*PI/n);c.closePath();c.fill();c.stroke()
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
  }
}
/** Surfaces calls this on the first request for one of the patterned floors. */
export function formMaterials(kit:Surfaces,key:string){
  const kind=key.slice(6) as Floor
  const map=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(552)
    drawFloor[kind](c,rng)
    for(let n=0;n<4200;n++){
      c.fillStyle=n%2?'#8884':'#5553';c.fillRect(rng()*w,rng()*h,1.6,1.6)
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  kit.set(key,new T.MeshStandardMaterial({map,roughness:kind==='checker'||kind==='squares'?.28:kind==='fan'||kind==='octagon'?.7:kind==='rosette'?.36:.45}))
}

export type Room={a:number,z:number,f:number,y:number,d:number,wall:number,farWall:number,gap:number,
  aprons:readonly {left:number,right:number}[],side:number,dir:number,ceiling:number,
  lights?:'line'|'cross'|'panel'|'disc',columns:number,
  /** Opening above the stairs: its ends along the platform, its sides. */
  well:readonly [number,number],holes:readonly (readonly [number,number])[]}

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
  if(form.ceiling==='flat')return f+form.height
  if(form.ceiling==='core')return f+coreCeiling
  if(!island||form.ceiling==='cove')return f+form.height+.35
  return f+form.height+(form.ceiling==='scoop'?.32:0)
}

/** Draws the ceiling and its lights. The caller keeps the slab above. */
export function formCeiling(b:Batch,form:Form,r:Room){
  // The block along the island carries its own lining.
  if(form.ceiling==='core')return
  const {a,z,f,y}=r,aisle=form.height
  // Only the warm ground light reaches a face that looks down. Photographs
  // of the bright ceilings are lighter and close to neutral. The narrow side
  // platforms need more of it than the islands.
  const bright=(form.bright??1)*(form.bright&&r.side<0?1.2:1)
  const lit=(c:number)=>form.bright?new T.Color(c).multiply(new T.Color().setRGB(bright,bright*1.03,bright*1.14)):c
  const panel=lit(form.panel??r.ceiling),inner=form.inner??panel
  const lamps=(fn:(d:number)=>void,step:number)=>{
    for(let d=r.d-Math.floor((r.d-a-1)/step)*step;d<z-1;d+=step)fn(d)
  }
  // Leave the well open where the stairs climb through the ceiling.
  const {well}=r,holes=[...r.holes].sort((p,q)=>p[0]-q[0])
  const inWell=(d:number,x:number,m=.7)=>d>well[0]-m&&d<well[1]+m&&holes.some(([l,h])=>x>l-.2&&x<h+.2)
  const plane=(points:ProfilePoint[],color:number|T.Color=panel,skin?:'ceiling-board'|'ceiling-boss')=>{
    const span=(u:number,v:number,p:ProfilePoint[])=>{
      if(p.length<2)return
      if(skin)b.sweep(skin,u,v,p,color,finishPitch[skin],4.2,...origin(r.d,finishPitch[skin]))
      else b.sweep('base',u,v,p,color,1,4.2)
    }
    const cut=holes.filter(([l,h])=>points.some(p=>p[0]>l)&&points.some(p=>p[0]<h))
    if(!cut.length)return span(a,z,points)
    span(a,well[0],points);span(well[1],z,points)
    let from=-99
    for(const [l,h] of cut){span(well[0],well[1],clip(points,from,l));from=h}
    span(well[0],well[1],clip(points,from,99))
  }
  const seams=(points:ProfilePoint[],step:number)=>{
    // One joint across the panels at every bay, a hand's breadth of shadow.
    for(let d=a+step;d<z;d+=step)if(!points.some(p=>inWell(d,p[0],0)))b.sweep('base',d-.012,d+.012,points.map(([x,h])=>[x,h-.006] as ProfilePoint),0x6f6c66)
  }
  if(form.ceiling==='cavern'){
    const mid=r.gap/2,half=(r.farWall-r.wall)/2,arch:ProfilePoint[]=[]
    for(let i=0;i<=18;i++){
      const t=PI*i/18
      arch.push([mid-half*Math.cos(t),f+2.75+(y+.1-f-2.75)*Math.sin(t)**.8,.72+.3*Math.sin(t)])
    }
    plane(arch);seams(arch,5.6)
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
  for(const {left,right} of r.aprons){
    const mid=(left+right)/2,w=right-left,centre=r.side>0
    // The nearer end of a side platform faces its own track.
    const s=mid<r.gap/2?1:-1,edge=s>0?right:left,back=s>0?left:right
    const slats=(x:number,h:number)=>{
      b.sweep('steel',a,z,[[x-.16,h],[x-.16,h+.09],[x+.16,h+.09],[x+.16,h]],0x9a9c9c)
      lamps(d=>b.box('lamp',d,x,h+.01,.21,.045,2.66,0xe8f0ff),2.8)
    }
    if(form.coping!==undefined&&centre)for(const o of [-1,1]){
      const e=o<0?left:right,p:ProfilePoint[]=[[e-o*.06,f+aisle-.34,.9],[e-o*.42,f+aisle-.006,1.05]]
      b.sweep('paint',a,z,o<0?p:p.reverse(),form.coping)
    }
    if(form.ceiling==='flat'){
      const h=f+aisle,p:ProfilePoint[]=[[left+.05,h],[right-.05,h]]
      if(!centre)p[s>0?0:1][0]=back
      if(form.baffle===(mid<r.gap/2?r.dir:-r.dir)){
        // Bright slats hang below a black void with the services in it.
        const [l,q]=[p[0][0],p[1][0]],top=Math.min(h+.3,y+.03)
        plane([[l,top],[q,top]],0x17181a)
        for(let x=l+.12;x<q-.05;x+=.24)plane([[x-.035,h+.1,.6],[x-.035,h],[x+.035,h],[x+.035,h+.1,.6]],0xc9cccd)
      }else if(form.boards||form.bosses)plane(p,panel,form.boards?'ceiling-board':'ceiling-boss')
      else{plane(p);seams(p,2.4)}
      if(form.groove!==undefined)for(const t of [.16,.21,.42,.47,.68,.73]){
        const x=back+s*w*t
        plane([[x-.035,h-.004],[x+.035,h-.004]],form.groove)
      }
      if(form.trough!==undefined&&!centre){
        // Two leaning sides, hung a little below the panels, hold the tubes.
        const at=(u:number)=>back+s*u,side=(p:ProfilePoint[])=>plane(s>0?p:p.reverse(),form.trough)
        side([[at(.3),h-.17],[at(.44),h-.008],[at(.8),h-.008],[at(.94),h-.17]])
        side([[at(.26),h-.004],[at(.26),h-.17],[at(.3),h-.17]])
        side([[at(.94),h-.17],[at(.98),h-.17],[at(.98),h-.004]])
        lamps(d=>{if(!inWell(d,at(.62)))b.box('lamp',d,at(.62),h-.05,.13,.05,1.3,0xe8f0ff)},2.8)
      }
      if(form.slats!==undefined&&!centre){
        plane([[back,h-.006],[back+s*.92,h-.006]].sort((p,q)=>p[0]-q[0]) as ProfilePoint[],0x241c18)
        for(let d=a+.2;d<z;d+=.42)if(!inWell(d,back+s*.46,.1))b.box('paint',d,back+s*.46,h-.05,.92,.1,.09,form.slats)
      }
      if(form.patches&&centre){
        // Two bays of a cross strip, then two bays over one row of columns.
        let n=0
        for(let d=a+4.8;d<z-4.8;d+=4.8,n++){
          const o=n%4<2?-1:1,t=n%2,lo=mid+o*(r.columns+(t?-.6:.6)),hi=mid+o*(t?r.columns+.6:w/2-.85)
          if(!inWell(d,lo,1.6)&&!inWell(d,hi,1.6))b.sweep('base',d-1.2,d+1.2,[[Math.min(lo,hi),h-.004],[Math.max(lo,hi),h-.004]],form.patches[t])
          if(!t&&!inWell(d,mid,1.6))b.sweep('base',d-1.2,d+1.2,[[mid-1.2,h-.004],[mid+1.2,h-.004]],form.patches[0])
        }
      }
      for(const x of centre?[left+.05,right-.05]:[edge-s*.05])
        b.sweep('base',a,z,[[x,y+.2,.7],[x,h,.95]],panel,1,4.2)
      for(const x of centre?[left+.62,right-.62]:[edge-s*.62])slats(x,h-.12)
      if(form.spine!==undefined&&centre){
        // The rows of columns carry a deep beam cased in bright metal.
        const u=r.columns+.45,v=u+1.15,low=h-.72
        for(const o of [-1,1]){
          const slope:ProfilePoint[]=[[mid+o*u,low,.72],[mid+o*(u+.5),low+.3,.88],[mid+o*v,h-.02,1.05]]
          plane(o<0?slope.reverse():slope,form.spine)
          seams(slope,1.2)
          lamps(d=>{if(!inWell(d,mid+o*v))b.box('lamp',d,mid+o*(v+.06),h-.06,.2,.05,2.66,0xe8f0ff)},2.8)
        }
        plane([[mid-u,low,.62],[mid,low,.6],[mid+u,low,.62]],panel)
      }
      // Fixtures over the walkway, clear of the columns and stairs.
      const kind=r.lights??'line',rows=centre?[left+w*.33,mid,right-w*.33]:form.row?[edge-s*form.row*.58,(edge-s*form.row+back)/2]:[back+s*w*.38]
      for(const x of rows)lamps(d=>{
        if(inWell(d,x))return
        if(kind==='disc'){b.pole('steel',d,x,h-.008,.18,.03,0xc9cac8);b.pole('lamp',d,x,h-.022,.15,.025,0xe8f0ff)}
        else{
          const [u,v]=kind==='panel'?[.58,.58]:kind==='cross'?[1.24,.2]:[.2,1.24]
          b.box('steel',d,x,h-.02,u+.09,.05,v+.09,0xc3c4c2);b.box('lamp',d,x,h-.036,u,.03,v,0xe8f0ff)
        }
      },2.8)
      continue
    }
    if(!centre||form.ceiling==='cove'){
      // The rear wall turns into the ceiling in a quarter ellipse.
      const reach=Math.min(2.6,w*.5),points:ProfilePoint[]=[]
      for(let i=0;i<=10;i++){
        const t=PI/2*i/10
        points.push([back+s*reach*(1-Math.cos(t)),f+2.75+(aisle+.35-2.75)*Math.sin(t),.78+.24*Math.sin(t)])
      }
      points.push([edge-s*.05,f+aisle+.35])
      plane(points);seams(points,1.4)
      b.sweep('base',a,z,[[edge-s*.05,f+aisle+.35],[edge-s*.05,y+.2]],panel,1,4.2)
      slats(edge-s*.62,f+aisle+.23)
      lamps(d=>{if(inWell(d,back+s*reach))return;b.box('steel',d,back+s*reach,f+aisle+.31,.36,.08,1.34,0x8a8d8e);b.box('lamp',d,back+s*reach,f+aisle+.255,.28,.03,1.24,0xe8f0ff)},2.8)
      continue
    }
    // Islands keep a low flat ceiling beside both rows of doors.
    const strip=Math.min(2.7,w*.31),l=left+strip,q=right-strip,h=f+aisle
    for(const o of [-1,1]){
      const e=o<0?left:right,i=o<0?l:q,top=form.ceiling==='scoop'?h+.32:h
      b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,top,.9]],panel,1,4.2)
      if(form.ceiling!=='scoop')plane([[e-o*.05,h],[i,h]],form.ceiling==='raised'?0xd3d1cb:panel)
      slats(e-o*.62,top-.12)
    }
    if(form.ceiling==='gable'){
      for(const o of [-1,1]){
        const e=o<0?l:q,p:ProfilePoint[]=[[e,h,.6],[e,h+.22,.82],[mid,h+1.42,1.05]]
        plane(p,inner);seams([p[1],p[2]],2.8)
        b.sweep('steel',a,z,[[e-o*.28,h+.02],[e-o*.05,h-.03],[e,h+.06]],0xc2c5c3)
        // Tubes climb the slope, end to end, between the ribs.
        lamps(d=>{
          for(const [u,v] of [[.12,.45],[.53,.86]]){
            const at=(t:number)=>b.coord(d+1.4,e+(mid-e)*t,h+.22+1.2*t-.07)
            b.rod('lamp',at(u),at(v),.03,0xeef2ff,.17)
          }
        },2.8)
      }
      b.sweep('steel',a,z,[[mid-.16,h+1.33],[mid,h+1.24],[mid+.16,h+1.33]],0xd6d7d3)
    }else if(form.ceiling==='raised'||form.ceiling==='vault'){
      const vault=form.ceiling==='vault',half=(q-l)/2,flat=vault?0:half*.34,points:ProfilePoint[]=[]
      // Hidden tubes behind the lip wash the curve from below.
      for(const o of [-1,1]){
        const e=o<0?l:q
        b.sweep('steel',a,z,[[e,h,.9],[e-o*.02,h-.09],[e-o*.34,h-.05],[e-o*.34,h+.14]],vault?0x8b8a86:0xb1ada4)
        b.sweep('strip',a,z,[[e-o*.12,h+.12],[e-o*.3,h+.12]],vault?0xfff1d6:0xffe58c)
      }
      for(let i=0;i<=16;i++){
        const u=i/8-1,x=Math.abs(u),reach=x*half
        const rise=reach<=flat?1:Math.sqrt(Math.max(0,1-((reach-flat)/(half-flat))**2))
        points.push([mid+u*half,h+.05+1.35*rise,vault?.75+.55*x:.95+.75*x])
      }
      plane(points,inner);seams(points,vault?1.4:2.8)
      if(vault&&form.ribs!==undefined)for(let d=a+.7;d<z-.7;d+=1.4)if(!points.some(p=>inWell(d,p[0],0)))
        b.sweep('base',d-.35,d+.35,points.map(([x,h,q])=>[x,h-.004,q] as ProfilePoint),form.ribs)
      if(vault)lamps(d=>{for(const x of [(left+l)/2+.5,(right+q)/2-.5])b.box('lamp',d,x,h-.012,.24,.03,1.22,0xe8f0ff)},2.8)
      else lamps(d=>{
        for(const x of [left+1.5,l-.38,q+.38,right-1.5]){
          b.pole('steel',d,x,h-.008,.13,.03,0xdadad6);b.pole('lamp',d,x,h-.02,.1,.025,0xfff8ea)
        }
        for(const x of [mid-.42,mid+.42])b.pole('lamp',d+1.4,x,h+1.385,.07,.025,0xfff3cf)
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
      plane(points);seams(points,1.4)
      lamps(d=>b.box('lamp',d,mid,low-.015,.24,.03,1.5,0xe8f0ff),2.8)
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

/** Last arguments of a sweep that counts its joints from the station. Far
 * down a line the repeats run out of digits and straight joints fray. */
const origin=(centre:number,pitch:number)=>[undefined,undefined,false,undefined,Math.round(centre/pitch)*pitch] as const

/** Stone base along the wall, up to a handrail. Name boards sit above it. */
export function formDado(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number,tile=0xe2ddcc,centre=(a+z)/2){
  if(form.lining==='bow'){
    // The panels stand forward at the floor, lean back to the wall at the
    // height of the lettering and close over the aisle below hidden tubes.
    const bow=[[.12,.34],[.4,.16],[.8,.06],[1.35,.03],[1.95,.06],[2.25,.17],[2.55,.33],[2.9,.6]]
    const line=(o:number)=>bow.map(([h,q],i)=>[x+s*(q+o),f+h,.72+.05*i] as ProfilePoint)
    b.sweep('wall-panel',a,z,line(0),tile,finishPitch['wall-panel'],1.6,...origin(centre,finishPitch['wall-panel']))
    b.sweep('rubber',a,z,[[x+s*.36,f],[x+s*.36,f+.12],[x+s*.3,f+.13]],0x2b2c2e)
    b.sweep('strip',a,z,[[x+s*.58,f+2.91],[x+s*.3,f+form.height-.04]],0xf4f7ff)
    // A ring of dark marble closes every fourth bay.
    for(let d=centre-Math.floor((centre-a-9.4)/18.8)*18.8-9.4;d<z-.3;d+=18.8)if(d>a+.3)
      b.sweep('granite',d-.19,d+.19,line(.012),0x6d7073,1.2,.38)
  }
  // Tiles above the line-coloured band can differ from those below it.
  if(form.upper!==undefined)b.sweep('wall-square',a,z,[[x+s*.006,2.77],[x+s*.006,f+form.height+.4]],form.upper,finishPitch['wall-square'],1.6,...origin(centre,finishPitch['wall-square']))
  if(form.dado===undefined)return
  const h=f+form.dadoHeight
  b.sweep('granite',a,z,[[x+s*.016,f+.1],[x+s*.016,h]],form.dado,1.2)
  b.sweep('steel',a,z,[[x+s*.012,h],[x+s*.045,h+.012],[x+s*.012,h+.03]],0x8d9091)
}

/** Patterned stones or two bands of coloured stone, laid over the paving. */
export function formFloor(b:Batch,form:Form,a:number,z:number,left:number,right:number,f:number,inset:[number,number],centre=(a+z)/2){
  if(form.stripe!==undefined)for(const t of [.36,.66]){
    const x=left+(right-left)*t
    b.sweep('paving',a,z,[[x-.2,f+.004],[x+.2,f+.004]],form.stripe,finishPitch.paving,1.55,...origin(centre,finishPitch.paving))
  }
  if(form.floor)b.sweep('floor-'+form.floor,a,z,[[left+inset[0],f+.006],[(left+right)/2,f+.006,1.1],[right-inset[1],f+.006]],0xffffff,floorPitch[form.floor],1.55,...origin(centre,floorPitch[form.floor]))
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
  if(form.pierWall!==undefined){
    // Two rows of panels up to the level of the platforms, under a coping.
    b.sweep('base',a,z,[[x-.13,-.2],[x-.13,1.62],[x+.13,1.62],[x+.13,-.2]],form.pierWall)
    b.sweep('steel',a,z,[[x-.17,1.6],[x-.17,1.68],[x+.17,1.68],[x+.17,1.6]],0x5d5f60)
    for(const o of [-1,1])b.sweep('steel',a,z,[[x+o*.134,.7],[x+o*.134,.73]],0x4d4f50)
  }
  for(let u=d+pitch/2-Math.floor((d+pitch/2-a-1)/pitch)*pitch;u<z-1;u+=pitch){
    if(form.pierShape)b.pole('base',u,x,top-h/2,.17,h,form.pier)
    else b.box('base',u,x,top-h/2,.34,h,.66,form.pier)
    b.box('base',u,x,.02,.352,.44,form.pierShape?.352:.672,0x34332f)
    if(form.pierLow!==undefined)b.box('base',u,x,.72,.348,.96,.668,form.pierLow)
  }
}
