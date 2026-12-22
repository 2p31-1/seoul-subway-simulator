import {hallAt} from './wide-hall.ts'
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
export type Floor='checker'|'fan'|'patch'|'clay'|'spot'|'slate'|'marble'|'grid'|'lattice'|'speckle'
type Row={route:string,ids:string[],ceiling?:Ceiling,panel?:string,inner?:string,floor?:Floor,dado?:string,dadoHeight?:number,dadoStone?:'marble'|'speckle'|'panel',lamps?:'cone'|'strip',coffer?:boolean,eave?:boolean,plank?:number,doorSpots?:boolean,lampPitch?:number,lampRows?:2,lampLine?:boolean,height?:number,width?:number,row?:number,jut?:[number,number],lift?:boolean|'pair',lean?:boolean,rib?:number,rise?:number,squares?:boolean,coveFrom?:number,stripe?:string,cross?:string,course?:string,lane?:string,laneGap?:number,laneFoot?:number,laneSides?:number,stone?:string,lines?:string,stud?:string,studRows?:boolean,ladder?:string,rowBars?:string,girder?:string,girderPitch?:number,crossWidth?:number,crossPitch?:number,upper?:string,skirt?:string,pier?:string,pierLow?:string,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:string,band?:string,bars?:string,core?:string,coreShape?:'bore',between?:string,betweenBand?:string,ribs?:string,pad?:string,down?:number,pit?:[number,number,number],hall?:[number,number,number,number,number]}
export type Form=Readonly<{ceiling?:Ceiling,panel?:number,inner?:number,floor?:Floor,dado?:number,dadoHeight:number,dadoStone?:'marble'|'speckle'|'panel',lamps?:'cone'|'strip',coffer?:boolean,/** The ceiling curves down to the screen-door heads outside the row of tubes. */eave?:boolean,/** Width of long ceiling panels laid along the platform. */plank?:number,/** Pairs of downlights over the doors in place of a row of tubes. */doorSpots?:boolean,/** Distance between fixtures along the platform. */lampPitch:number,/** Two fixtures end to end over a narrow platform. */lampRows?:2,/** The row over the walkway is one unbroken line of tubes. */lampLine?:boolean,height:number,/** Broad side platforms: depth to the wall and to the columns, from the edge. */width?:number,row?:number,/** Beyond this distance past the centre the wall steps forward to the given depth. */jut?:[from:number,depth:number],/** Escalators beside the stairs. One stands on either side of an island and against the wall of a side platform, a pair on the platform side of the stairs. */lift?:boolean|'pair',/** The walls lean back and curve into the ceiling. */lean?:boolean,/** Distance between the ribs of a coved ceiling. */rib?:number,rise?:number,stripe?:number,cross?:number,course?:number,lane?:number,/** From the row of columns to the guiding path, towards the doors. */laneGap:number,/** Instead of the whole platform, the path starts at the stairs and turns to the doors after this distance. */laneFoot?:number,/** Colour of speckled granite paving. */stone?:number,/** Stairs down to another line start this far from the middle of an island. */down?:number,/** Direction of the platform, top step from the centre and sense of the descent, both towards the end of the line. */pit?:[dir:number,top:number,sense:number],/** Direction of the platform, line end, near and far limits from the centre and depth from the edge. */hall?:[dir:number,end:number,near:number,far:number,depth:number],/** Square panels on a shallow vault or a cove. */squares?:boolean,/** Height at which a cove leaves the wall. */coveFrom:number,/** One path along each side of an island, this far from its edge. */laneSides?:number,/** Colour of a stone grid in place of black. */lines?:number,stud?:number,studRows?:boolean,ladder?:number,rowBars?:number,girder?:number,girderPitch:number,crossWidth:number,crossPitch:number,upper?:number,skirt?:number,pier?:number,pierLow?:number,pierShape?:'round',outer?:'curve'|'joints'|'lines',outerTop?:number,band?:number,bars?:number,core?:number,coreShape?:'bore',between?:number,betweenBand?:number,ribs?:number,pad?:number,glow:number}>
const hex=(s?:string)=>s===undefined?undefined:parseInt(s.slice(1),16)
const merged=new Map<string,Row>()
for(const r of rows as Row[])for(const id of r.ids)merged.set(r.route+'/'+id,{...merged.get(r.route+'/'+id),...r})
const forms=new Map<string,Form>()
for(const [key,r] of merged)forms.set(key,{
  ceiling:r.ceiling,panel:hex(r.panel),inner:hex(r.inner),floor:r.floor,dado:hex(r.dado),dadoHeight:r.dadoHeight??1.1,dadoStone:r.dadoStone,lamps:r.lamps,coffer:r.coffer,eave:r.eave,plank:r.plank,doorSpots:r.doorSpots,lampPitch:r.lampPitch??2.8,lampRows:r.lampRows,lampLine:r.lampLine,height:r.height??3.3,width:r.width,row:r.row,jut:r.jut,lift:r.lift,lean:r.lean,rib:r.rib,rise:r.rise,
  squares:r.squares,coveFrom:r.coveFrom??2.75,stripe:hex(r.stripe),cross:hex(r.cross),course:hex(r.course),lane:hex(r.lane),laneGap:r.laneGap??1,laneFoot:r.laneFoot,down:r.down,pit:r.pit,hall:r.hall,laneSides:r.laneSides,stone:hex(r.stone),lines:hex(r.lines),stud:hex(r.stud),studRows:r.studRows,ladder:hex(r.ladder),rowBars:hex(r.rowBars),girder:hex(r.girder),girderPitch:r.girderPitch??5.6,crossWidth:r.crossWidth??.3,crossPitch:r.crossPitch??8.4,upper:hex(r.upper),
  skirt:hex(r.skirt),pier:hex(r.pier),pierLow:hex(r.pierLow),pierShape:r.pierShape,outer:r.outer,outerTop:hex(r.outerTop),band:hex(r.band),bars:hex(r.bars),core:hex(r.core),coreShape:r.coreShape,between:hex(r.between),betweenBand:hex(r.betweenBand),ribs:hex(r.ribs),pad:hex(r.pad),
  // Lines 7 and 8 were surveyed from lit ceilings. The scene lamps point
  // down and leave these colours at about a fifth of the photographs.
  glow:/^K[78]\//.test(key)?2.4:1
})
/** Branch trains to Macheon share the platforms of Line 5. */
export function platformForm(route:string,id:string){return forms.get(route.replace(/^K5M$/,'K5')+'/'+id)}

/** Repeat of each floor pattern in metres: 0.4 m black and white stones,
 * fans of small setts 0.6 m across, 0.3 m clay tiles with odd patches,
 * plain yellow-brown clay, pale 0.4 m stones with a few black ones,
 * dark 0.3 × 0.6 m slabs laid aslant in running bond, and 0.2 m pink
 * tiles in fours between single rows of grey stone. */
const floorPitch={checker:1.6,fan:1.2,patch:4.8,clay:2.4,spot:4.8,slate:1.2*Math.SQRT2,lattice:2} as const
export const formKeys=['floor-checker','floor-fan','floor-patch','floor-clay','floor-spot','floor-slate','floor-lattice']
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
  slate(c,rng){
    // Turned by 45°, four courses fill the square repeat exactly.
    const u=512/(4*Math.SQRT2),tones=['#706f6c','#666563','#7b7a76','#5e5d5b','#73706c']
    c.fillStyle='#a19a88';c.fillRect(0,0,512,512)
    c.save();c.rotate(PI/4)
    for(let i=-5;i<5;i++)for(let j=-2;j<6;j++){
      const x=((i&1)+2*j)*u,y=i*u
      // The slab one repeat away along either edge has the same tone.
      c.fillStyle=tones[(((i%4+4)%4)*2+((j+Math.floor(i/2))%2+2)%2)%5]
      c.fillRect(x+1.5,y+1.5,2*u-3,u-3)
    }
    c.restore()
    for(let n=0;n<2600;n++){c.fillStyle=n%2?'#8b8e9030':'#3b3e4030';c.fillRect(rng()*512,rng()*512,2+rng()*9,1.4)}
  },
  lattice(c,rng){
    c.fillStyle='#7d6c62';c.fillRect(0,0,512,512)
    const size=512/10
    for(let i=0;i<10;i++)for(let j=0;j<10;j++){
      c.fillStyle=i%5===4||j%5===4?['#6f6862','#77706a'][(i+j)%2]:['#c9aca0','#c3a497','#cdb2a6'][Math.floor(rng()*3)]
      c.fillRect(i*size+1,j*size+1,size-2,size-2)
    }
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
  aprons:readonly {left:number,right:number,fence:number}[],side:number,single:boolean,mixed?:boolean,ceiling:number,/** Direction of the course. */dir?:number,
  /** Lamplight on a ceiling whose colour comes from the station survey. */
  glow:number,  lights?:'line'|'cross'|'panel'|'disc',stairs:readonly [d:number,x:number,width:number]}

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
  if(!island||form.ceiling==='cove')return f+form.height+.35
  return f+form.height+(form.ceiling==='scoop'?.32:0)
}

/** Bright panels look paler than their paint. Beige ones lose most colour
 * in the photographs, the yellow, green and blue ones very little. */
function lamplit(hex:number,glow:number){
  const c=new T.Color(hex)
  if(glow===1)return c
  const [r,g,b]=[hex>>16,hex>>8&255,hex&255],grey=c.r*.3+c.g*.59+c.b*.11
  const beige=r>=g&&g>b&&(r-b)/r<.4
  return c.lerp(new T.Color(grey,grey,grey),beige?.45:.12).multiplyScalar(glow)
}
/** Survey photographs were taken under warm lamps. The scene lights the
 * panel again, so take a quarter of the tint out. */
function lit(color:number,glow:number){
  if(glow===1)return color
  const c=new T.Color(color),grey=.2126*c.r+.7152*c.g+.0722*c.b
  return c.lerp(new T.Color(grey,grey,grey),.25).getHex()
}

/** Draws the ceiling and its lights. The caller keeps the slab above. */
export function formCeiling(b:Batch,form:Form,r:Room){
  const {a,z,f,y}=r,aisle=form.height
  // Lines 7 and 8 state their own brightness. Lines 5 and 6 pass one that
  // only applies to the surveyed colour.
  const paint=(c:number)=>form.glow===1?c:lamplit(c,form.glow)
  const panel=paint(form.panel??lit(r.ceiling,r.glow)),inner=form.inner===undefined?panel:paint(form.inner),beam=form.girder===undefined?undefined:paint(form.girder)
  const glow=form.panel===undefined?r.glow:1
  const lamps=(fn:(d:number)=>void,step:number)=>{
    for(let d=r.d-Math.floor((r.d-a-1)/step)*step;d<z-1;d+=step)fn(d)
  }
  // Leave the well open where the stairs climb through the ceiling.
  const [foot,sx,width]=r.stairs,well=[foot-.3,foot+9.4],lo=sx-width/2-.1,hi=sx+width/2+.1
  const inWell=(d:number,x:number,m=.7)=>d>well[0]-m&&d<well[1]+m&&x>lo-.2&&x<hi+.2
  const plane=(points:ProfilePoint[],color:T.Color|number=panel)=>{
    const span=(u:number,v:number,p:ProfilePoint[])=>{if(p.length>1)b.sweep('base',u,v,color===panel?p.map(([x,h,k])=>[x,h,(k??1)*glow]):p,color,1,4.2)}
    if(points.every(p=>p[0]<lo)||points.every(p=>p[0]>hi))return span(a,z,points)
    span(a,well[0],points);span(well[1],z,points)
    span(well[0],well[1],clip(points,-99,lo));span(well[0],well[1],clip(points,hi,99))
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
  for(const {left,right,fence} of r.aprons){
    const mid=(left+right)/2,w=right-left,centre=r.mixed?fence===0:r.side>0&&!r.single
    // The nearer end of a side platform faces its own track.
    const s=(r.single?mid<0:mid<r.gap/2)?1:-1,edge=s>0?right:left,back=s>0?left:right
    const slats=(x:number,h:number)=>{
      b.sweep('steel',a,z,[[x-.16,h],[x-.16,h+.09],[x+.16,h+.09],[x+.16,h]],0x9a9c9c)
      lamps(d=>b.box('lamp',d,x,h+.01,.21,.045,2.66,0xe8f0ff),2.8)
    }
    if(form.ceiling==='flat'){
      const rim=form.eave?1.02:.05,h=f+aisle,p:ProfilePoint[]=[[left+rim,h],[right-rim,h]]
      if(!centre)p[s>0?0:1][0]=back
      // A coffer raises the panels over the wall half of a broad platform.
      const step=edge-s*w*.46,lift=(x:number)=>form.coffer&&!centre&&(x-step)*s<0?.42:0
      if(form.coffer&&!centre){
        const raised=h+lift(back),low:ProfilePoint[]=[[step,h],[edge-s*.05,h]],high:ProfilePoint[]=[[back,raised],[step,raised]]
        for(const q of [low,high]){if(q[0][0]>q[1][0])q.reverse();plane(q);seams(q,1.4)}
        b.sweep('base',a,z,[[step,h,.42],[step,raised,.3]],panel,1,4.2)
      }else{plane(p);seams(p,form.plank?2.8:form.glow>1?1.4:2.4)}
      // Lines 7 and 8 have square panels, so joints also run lengthwise.
      const across=form.plank??1.4
      // The same panels and lamps go on over a hall behind the wall.
      const hall=centre?undefined:hallAt(form,r.d,s>0?r.wall:r.farWall,s,r.dir)
      if(hall){
        const {from,to,rear}=hall,l=Math.min(rear,back),q=Math.max(rear,back)
        b.sweep('base',from,to,[[l,h,glow],[q,h,glow]],panel,1,4.2)
        for(let x=l+across;x<q-.3;x+=across)b.sweep('base',from,to,[[x-.01,h-.006],[x+.01,h-.006]],0x6f6c66,1,30)
        for(let d=from+1.4;d<to-.3;d+=1.4)b.sweep('base',d-.012,d+.012,[[l,h-.006],[q,h-.006]],0x6f6c66)
        lamps(d=>{if(d>from+.8&&d<to-.8)for(const x of [back-s*1.2,rear+s*4.4,rear+s*1.6]){
          b.box('steel',d,x,h-.02,.29,.05,1.33,0xc3c4c2);b.box('lamp',d,x,h-.036,.2,.03,1.24,0xe8f0ff)
        }},form.lampPitch)
      }
      if(form.glow>1)for(let x=p[0][0]+across;x<p[1][0]-across*.36;x+=across){
        const line=(u:number,v:number)=>b.sweep('base',u,v,[[x-.01,h+lift(x)-.006],[x+.01,h+lift(x)-.006]],0x6f6c66,1,30)
        if(x>lo&&x<hi){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      for(const o of centre?[-1,1]:[s]){
        const e=o<0?left:right,curve:ProfilePoint[]=[]
        if(form.eave){
          // The head of the screen doors ends 2.92 m above the platform.
          for(let i=0;i<=5;i++){
            const t=PI/2*i/5
            curve.push([e-o*(rim-.76*Math.sin(t)),h-(aisle-2.94)*(1-Math.cos(t)),.98-.2*Math.sin(t)])
          }
          plane(curve);seams(curve,5.6)
        }else b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,h,.95]],panel,1,4.2)
        if(form.doorSpots)lamps(d=>{
          for(const q of [.62,1.02])b.pole('lamp',d,e-o*q,h-.012,.085,.025,0xeef2ff)
        },2.8)
        else slats(e-o*(form.eave?1.1:.62),h-.12)
      }
      // Boxed beams hang below the panels, one along the platform carrying
      // the lamps and the rest across it.
      const drop=form.girder===undefined?0:.2,axis=centre?mid:back+s*w*.38
      if(drop){
        const u=edge-s*1.05
        lamps(d=>{if(!inWell(d,axis,.5))b.box('base',d,(back+u)/2,h-drop/2+.01,Math.abs(u-back),drop+.02,.46,beam)},form.girderPitch)
        const along=inWell((well[0]+well[1])/2,axis,0)?[[a,well[0]-.4],[well[1]+.4,z]]:[[a,z]]
        for(const [u0,u1] of along)b.sweep('base',u0,u1,[[axis-.27,h],[axis-.27,h-drop],[axis+.27,h-drop],[axis+.27,h]],beam,1,4.2)
      }
      // Fixtures over the walkway, clear of the columns and stairs.
      const kind=r.lights??'line',rows=form.core!==undefined?[left+w*.25,right-w*.25]:centre?[left+w*.33,mid,right-w*.33]:form.lampRows===2?[edge-s*w*.36,edge-s*w*.72]:form.row?[edge-s*form.row*.58,(edge-s*form.row+back)/2]:w>6.5?[edge-s*w*.38,back+s*w*.22]:[back+s*w*.38]
      if(form.lamps==='strip'&&!centre){
        // One luminous channel runs the whole length, with a cove at the wall.
        const run=(u:number,v:number)=>{
          b.sweep('steel',u,v,[[axis-.24,h-.004],[axis-.24,h-.03],[axis+.24,h-.03],[axis+.24,h-.004]],0xc9cac8,1,4.2)
          b.sweep('lamp',u,v,[[axis-.2,h-.034],[axis+.2,h-.034]],0xe8f0ff,1,4.2)
          for(let d=u+1.2;d<v-.2;d+=1.2)b.box('steel',d,axis,h-.036,.4,.012,.03,0xb4b6b4)
        }
        if(inWell((well[0]+well[1])/2,axis)){run(a,well[0]);run(well[1],z)}else run(a,z)
        b.sweep('lamp',a,z,[[back+s*.05,h-.02],[back+s*.13,h-.02]],0xe8f0ff,1,4.2)
        continue
      }
      if(form.lampLine){
        const x=rows.shift()!,line=(u:number,v:number)=>{
          b.sweep('steel',u,v,[[x-.17,h-.004],[x-.17,h-.05],[x+.17,h-.05],[x+.17,h-.004]],0xc3c4c2,1,4.2)
          for(const o of [-.08,.08])b.sweep('lamp',u,v,[[x+o-.045,h-.054],[x+o+.045,h-.054]],0xe8f0ff,1,4.2)
        }
        if(inWell((well[0]+well[1])/2,x)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      for(const [i,x] of rows.entries())lamps(d=>{
        // The aisle behind the columns ends where the wall steps forward.
        if(inWell(d,x)||i&&form.jut&&(d-r.d)*s>form.jut[0]-.7)return
        if(kind==='disc'){b.pole('steel',d,x,h-.008,.18,.03,0xc9cac8);b.pole('lamp',d,x,h-.022,.15,.025,0xe8f0ff)}
        else{
          const [u,v]=kind==='panel'?[.58,.58]:kind==='cross'?[1.24,.2]:[.2,1.24]
          const under=h+lift(x)-drop
          b.box('steel',d,x,under-.02,u+.09,.05,v+.09,0xc3c4c2);b.box('lamp',d,x,under-.036,u,.03,v,0xe8f0ff)
        }
      },form.lampPitch)
      continue
    }
    if(form.ceiling==='beams'){
      // Cross beams with a tube on their underside. Shallow arches of long
      // panels span between them, from the doors to the row of columns.
      const far=centre?back+s*.05:form.row?edge-s*form.row:back+s*w*.5,near=edge-s*.05,h=f+aisle,half=(near-far)/2,points:ProfilePoint[]=[]
      for(let i=0;i<=10;i++){const u=i/5-1;points.push([far+half*(u+1),h+.34+.62*(1-u*u),.72+.2*(1-u*u)])}
      plane(points)
      // Joints run along the platform, one for each strip of the arch.
      for(const i of [2,4,6,8]){const [x,y1]=points[i];plane([[x-.012,y1-.008],[x+.012,y1-.008]],0x6f6c66)}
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
      // The rear wall turns into the ceiling in a quarter ellipse.
      const reach=Math.min(2.6,w*.5),foot=form.coveFrom,points:ProfilePoint[]=[]
      for(let i=0;i<=10;i++){
        const t=PI/2*i/10
        points.push([back+s*reach*(1-Math.cos(t)),f+foot+(aisle+.35-foot)*Math.sin(t),.78+.24*Math.sin(t)])
      }
      points.push([edge-s*.05,f+aisle+.35])
      plane(points);seams(points,form.rib??1.4)
      // Joints along the curve where its panels are nearly square.
      if(form.squares)for(const i of [2,5,8]){
        const [[x,h],[u,v]]=[points[i],points[i+1]],n=Math.hypot(u-x,v-h),k=.02/n
        const line=(from:number,to:number)=>b.sweep('base',from,to,[[x+s*.006,h-.006],[x+(u-x)*k+s*.006,h+(v-h)*k-.006]],0x6f6c66,1,30)
        if(inWell((well[0]+well[1])/2,x,0)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      b.sweep('base',a,z,[[edge-s*.05,f+aisle+.35],[edge-s*.05,y+.2]],panel,1,4.2)
      slats(edge-s*.62,f+aisle+.23)
      lamps(d=>{if(inWell(d,back+s*reach))return;b.box('steel',d,back+s*reach,f+aisle+.31,.36,.08,1.34,0x8a8d8e);b.box('lamp',d,back+s*reach,f+aisle+.255,.28,.03,1.24,0xe8f0ff)},2.8)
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
        plane(p,inner);seams([p[1],p[2]],2.8)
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
      plane(points,inner);seams(points,vault?1.4:2.8)
      // Square panels: joints also follow the platform on a shallow vault.
      if(form.squares)for(let i=1;i<10;i++){
        const u=i/5-1,x=mid+u*half,rise=h+.044+top*Math.sqrt(Math.max(0,1-u*u))
        const line=(from:number,to:number)=>b.sweep('base',from,to,[[x-.012,rise],[x+.012,rise]],0x6f6c66,1,30)
        if(inWell((well[0]+well[1])/2,x,0)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      if(vault)lamps(d=>{for(const x of [(left+l)/2+.5,(right+q)/2-.5])b.box('lamp',d,x,h-.012,.24,.03,1.22,0xe8f0ff)},2.8)
      else lamps(d=>{
        for(const x of [left+1.5,l-.38,q+.38,right-1.5]){
          b.pole('steel',d,x,h-.008,.13,.03,0xdadad6);b.pole('lamp',d,x,h-.02,.1,.025,0xfff8ea)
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

/** Stone base along the wall, up to a handrail. Name boards sit above it. */
export function formDado(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number){
  // Tiles above the line-coloured band can differ from those below it.
  if(form.upper!==undefined)b.sweep('wall-square',a,z,[[x+s*.006,2.77],[x+s*.006,f+form.height+.4]],form.upper,finishPitch['wall-square'],1.6)
  if(form.ribs!==undefined)ribbedWall(b,a,z,x,s,f,form.height,form.ribs)
  if(form.dado===undefined)return
  const h=f+form.dadoHeight
  const stone=`wall-${form.dadoStone??'granite'}` as const
  b.sweep(stone,a,z,[[x+s*.016,f+.1],[x+s*.016,h]],form.dado,finishPitch[stone])
  b.sweep('steel',a,z,[[x+s*.012,h],[x+s*.045,h+.012],[x+s*.012,h+.03]],0x8d9091)
}

/** Lane of one escalator with its balustrades. */
export const liftWidth=1.3
/** A stopped escalator on the slope of the stairs beside it. The treads are
 * narrower than a flight of stairs, which keeps passengers on the stairs. */
export function escalator(b:Batch,d:number,x:number,f:number,count:number){
  const run=.292,rise=.157,length=Math.hypot(run,rise)*count,angle=Math.atan(rise/run),mid=d+count*run/2,h=f+count*rise/2
  for(let j=0;j<count;j++){
    const top=f+(j+1)*rise
    b.box('rubber',d+j*run,x,top-.2,.94,.4,run+.002,0x2b2d30)
    b.box('steel',d+j*run-.135,x,top,.94,.012,.03,0x6b6e70)
  }
  for(const o of [-1,1]){
    const q=x+o*(liftWidth/2-.09)
    b.box('steel',mid,q,h-.02,.14,.42,length,0x8d9294,0,angle)
    b.box('paint',mid,q,h+.5,.05,.66,length,0x4f8f72,0,angle)
    b.box('rubber',mid,q,h+.87,.1,.07,length,0x1d2223,0,angle)
    b.box('steel',d-.45,q,f+.42,.13,.84,.62,0x8d9294)
    b.box('rubber',d-.45,q,f+.88,.11,.08,.7,0x1d2223)
  }
  b.box('steel',d-.55,x,f+.012,1.06,.024,.8,0x8a8b8a)
}
export type WallRun=[x:number,sign:number,a:number,z:number]
/** One wall in stretches of equal depth. The far wall belongs to the other
 * direction, so its step lies at the opposite end of the station. */
export function wallRuns(form:Form|undefined,a:number,z:number,d:number,x:number,sign:number,dir?:number):WallRun[]{
  const hall=hallAt(form,d,x,sign,dir)
  if(hall)return [[x,sign,a,hall.from],[hall.rear,sign,hall.from,hall.to],[x,sign,hall.to,z]]
  if(!form?.jut||form.width===undefined)return [[x,sign,a,z]]
  const [from,depth]=form.jut,at=d+sign*from,face=x+sign*(form.width-depth)
  return sign>0?[[x,sign,a,at],[face,sign,at,z]]:[[face,sign,a,at],[x,sign,at,z]]
}
/** The tiled end where the wall steps forward. */
export function formStep(b:Batch,form:Form,d:number,x:number,sign:number,f:number,top:number,key:string,tile:number,color:number){
  if(!form.jut||form.width===undefined)return
  const at=d+sign*form.jut[0],face=x+sign*(form.width-form.jut[1])
  const point=(u:number,h:number)=>b.coord(at,u,h),lit=(k:number)=>new T.Color(color).multiplyScalar(k)
  // The courses run upwards in the texture, as on the wall itself.
  for(const [lo,hi,k] of [[-.36,.86,.36],[.86,1.8,.74],[1.8,top,.95]] as const)
    b.quad(key,point(x,hi),point(x,lo),point(face,lo),point(face,hi),lit(k),tile)
  b.box('base',at-sign*.006,(x+face)/2,f+.06,Math.abs(face-x),.12,.012,0x2a2829)
}

/** Patterned stones or two bands of coloured stone, laid over the paving. */
export function formFloor(b:Batch,form:Form,a:number,z:number,left:number,right:number,f:number,inset:[number,number],stairs?:Room['stairs'],posts?:[number,number]){
  const lo=left+inset[0],hi=right-inset[1]
  if(form.stripe!==undefined&&form.floor==='clay'){
    // White joints beside both rows of columns and across at each bay.
    for(const x of [left+1.95,right-1.95])b.sweep('paving',a,z,[[x-.06,f+.011],[x+.06,f+.011]],form.stripe,finishPitch.paving,1.55)
    for(let d=a+1.55;d<z-.5;d+=3.1)b.sweep('paving',d-.05,d+.05,[[lo,f+.012],[hi,f+.012]],form.stripe,finishPitch.paving,1.55)
  }else if(form.stripe!==undefined)for(const t of [.36,.66]){
    const x=left+(right-left)*t
    b.sweep('paving',a,z,[[x-.2,f+.004],[x+.2,f+.004]],form.stripe,finishPitch.paving,1.55)
  }
  // Short bars of coloured stone in two staggered rows.
  if(form.bars!==undefined)for(let d=a+2,i=0;d<z-1;d+=2.4,i++){
    const x=left+(right-left)*(i%2?.36:.66)
    b.sweep('paving',d-.2,d+.2,[[x-.6,f+.004],[x+.6,f+.004]],form.bars,finishPitch.paving,1.55)
  }
  // Pale studs guide along the platform, down the middle of an island or
  // between the doors and the row of columns.
  if(form.lane!==undefined&&form.laneFoot&&stairs&&posts){
    // A short path leaves the middle of the stairs and turns to the doors.
    const [foot,axis,span]=stairs,s=posts[1],turn=foot-.75-form.laneFoot,door=(s<0?right:left)+s*1.02
    const low=new T.Color(form.lane).multiplyScalar(.52),bars=[-.108,-.036,.036,.108]
    const strip=(u:number,v:number,from:number,to:number)=>b.sweep('base',u,v,[[from,f+.009],[to,f+.009]],low,1,4.2)
    const across=(d:number,from:number,to:number)=>{
      strip(d-.15,d+.15,from,to)
      for(const o of bars)b.sweep('base',d+o-.022,d+o+.022,[[from,f+.014],[to,f+.014]],form.lane!,1,4.2)
    }
    across(foot-.6,axis-span/2+.1,axis+span/2-.1)
    strip(turn+.15,foot-.75,axis-.15,axis+.15)
    for(const o of bars)b.sweep('base',turn+.15,foot-.75,[[axis+o-.022,f+.014],[axis+o+.022,f+.014]],form.lane,1,4.2)
    across(turn,Math.min(door,axis-.15),Math.max(door,axis+.15))
  }else if(form.lane!==undefined){
    const xs=posts?[posts[0]-posts[1]*form.laneGap]:form.laneSides?[left+form.laneSides,right-form.laneSides]:[(lo+hi)/2]
    // The path ends where the wall steps forward.
    const step=form.jut&&stairs&&posts?stairs[0]+9.5-posts[1]*form.jut[0]:undefined
    const from=step!==undefined&&posts![1]>0?Math.max(a,step):a,to=step!==undefined&&posts![1]<0?Math.min(z,step):z
    // It breaks off at stairs that stand in its way.
    const cut=(x:number)=>stairs&&Math.abs(x-stairs[1])<stairs[2]/2+.25?[[from,Math.min(to,stairs[0]-1.4)],[Math.max(from,stairs[0]+10.2),to]]:[[from,to]]
    if(from<to)for(const x of xs)for(const [from,to] of cut(x)){
      // Four raised bars to each tile, with dirt between them.
      b.sweep('base',from,to,[[x-.15,f+.009],[x+.15,f+.009]],new T.Color(form.lane).multiplyScalar(.52),1,4.2)
      for(const o of [-.108,-.036,.036,.108])b.sweep('base',from,to,[[x+o-.022,f+.014],[x+o+.022,f+.014]],form.lane,1,4.2)
    }
  }
  // Dark stone courses across the platform on the later extensions.
  if(form.cross!==undefined)for(let d=a+form.crossPitch/2;d<z-1;d+=form.crossPitch)
    b.sweep('paving',d-form.crossWidth/2,d+form.crossWidth/2,[[lo,f+.007],[hi,f+.007]],form.cross,finishPitch.paving,1.55)
  // A coloured course follows the platform and others cross it. With studs
  // the courses run in pairs, and polished squares mark where they meet.
  if(form.course!==undefined){
    const mid=(lo+hi)/2,w=form.stud===undefined?.2:.17,pair=form.stud===undefined?[0]:[-.52,.52]
    for(const x of pair)b.sweep('paving',a,z,[[mid+x-w,f+.006],[mid+x+w,f+.006]],form.course,finishPitch.paving,1.55)
    for(let d=a+4.6;d<z-2;d+=8.4)for(const o of pair){
      b.sweep('paving',d+o-w,d+o+w,[[lo,f+.009],[hi,f+.009]],form.course,finishPitch.paving,1.55)
      if(form.stud!==undefined)for(const x of pair)b.box('granite',d+o,mid+x,f+.004,2*w,.02,2*w,form.stud)
    }
  }else if(form.stud!==undefined&&form.studRows){
    // Single dark slabs alternate between two rows along the platform.
    for(let d=a+2.4,i=0;d<z-1;d+=2.4,i++)b.box('granite',d,(lo+hi)/2+(i%2?.6:-.6),f+.004,.6,.02,.6,form.stud)
  }else if(form.stud!==undefined)for(let d=a+4.6;d<z-2;d+=8.4)for(const u of [-.6,.6])for(const v of [-.6,.6])
    b.box('granite',d+u,(lo+hi)/2+v,f+.004,.4,.02,.4,form.stud)
  // Grey slabs barred with black lead up to the foot of the stairs.
  if(form.ladder!==undefined&&stairs){
    const [foot,x,width]=stairs,start=Math.max(a+1,foot-9.6)
    b.sweep('granite',start,foot-.75,[[x-width/2,f+.008],[x+width/2,f+.008]],form.ladder,1.2,1.55)
    for(let d=start+.6;d<foot-.9;d+=1.2)b.box('granite',d,x,f+.004,width,.02,.3,0x2a2a2e)
  }
  // Broad dark slabs lie across the row of columns, three to each bay.
  // They reach further on the wall side. The widths are estimates.
  if(form.rowBars!==undefined&&posts){
    const [x,s]=posts,u=Math.max(lo,Math.min(x-s*.62,x+s*1.25)),v=Math.min(hi,Math.max(x-s*.62,x+s*1.25)),mid=(a+z)/2,pitch=6.2/3
    for(let i=Math.ceil((a+.5-mid)/pitch);mid+i*pitch<z-.5;i++)
      b.box('granite',mid+i*pitch,(u+v)/2,f+.003,v-u,.02,pitch*.5,form.rowBars)
  }
  if(form.floor==='marble')b.sweep('wall-marble',a,z,[[lo,f+.006],[(left+right)/2,f+.006,1.1],[hi,f+.006]],0xd8d2cb,finishPitch['wall-marble'],1.55)
  // Granite with fine grain and faint joints.
  if(form.floor==='speckle')b.sweep('wall-speckle',a,z,[[lo,f+.006],[(left+right)/2,f+.006,1.1],[hi,f+.006]],form.stone??0xcfc8bb,finishPitch['wall-speckle'],1.55)
  if(form.floor==='grid'){
    // Black stone lines frame squares of pale paving.
    const dark=form.lines??0x2f2c2c,step=form.lines===undefined?2.4:1.5,w=.09,n=Math.max(1,Math.round((hi-lo)/step))
    for(let i=0;i<=n;i++){
      const x=Math.min(hi-w,Math.max(lo+w,lo+(hi-lo)*i/n))
      b.sweep('paving',a,z,[[x-w,f+.005],[x+w,f+.005]],dark,finishPitch.paving,1.55)
    }
    for(let d=a+step;d<z;d+=step)b.sweep('paving',d-w,d+w,[[lo,f+.007],[hi,f+.007]],dark,finishPitch.paving,1.55)
  }
  if(form.floor&&form.floor!=='marble'&&form.floor!=='speckle'&&form.floor!=='grid')b.sweep('floor-'+form.floor,a,z,[[left+inset[0],f+.006],[(left+right)/2,f+.006,1.1],[right-inset[1],f+.006]],0xffffff,floorPitch[form.floor],1.55)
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
    // The band of the line crosses the pilasters.
    if(form.betweenBand!==undefined)b.sweep('base',a,z,[[x+s*.178,2.05],[x+s*.178,2.42]],form.betweenBand,1,4.2)
    for(let u=d-Math.floor((d-a-1)/1.2)*1.2;u<z;u+=1.2)b.sweep('base',u-.006,u+.006,[[near,.25],[near,top]],joint)
  }
  for(let u=d+3-Math.floor((d+2-a)/6)*6;u<z-1;u+=6)b.box('base',u,x,(top-.03)/2,.34,top+.79,.5,tone)
}
