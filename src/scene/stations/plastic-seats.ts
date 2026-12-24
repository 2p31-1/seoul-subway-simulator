import * as T from 'three'
import {random,type Batch} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import rows from '../../../native/metal/src/port/data/plastic-seats.json' with {type:'json'}

// Moulded plastic seats in rings around island columns of lines 3 and 4. Colours were read from the
// photographs listed in docs/seoul-line34-platforms.md. Sizes and the choice
// of columns are estimates.
type Row={route:string,ids:string[],ring?:string[],plinth?:string,top?:string,bands?:[number,number,string][],/** The bands are courses of tiles with joints. */bandTile?:boolean,steel?:[number,number,number][],octagon?:boolean,fan?:number,stripe?:[number,string,'steel'?][],spiral?:Spiral,fret?:[number,number,string][],twin?:string}
/** `bands` are painted or tiled hoops: height above the platform, depth, colour.
 * `steel` lists metal collars: height, depth, projection from the column.
 * `stripe` lists upright tile strips on four sides, widest first: width, colour, and
 * whether the strip is a polished steel sheet.
 * `fan` is the span of the slats spread over the column head. */
/** `fret` are hoops with a raised meander, as `bands`. `twin` is the colour of
 * benches of ten seats, back to back along the middle of the island. */
/** Coloured tiles that climb round the column: single tiles or wide bands. */
type Spiral='steps'|'bands'
export type Seats=Readonly<{ring?:number[],plinth:number,top:number,bands:[number,number,number][],bandTile?:boolean,steel:readonly [number,number,number][],octagon:boolean,fan:number,stripe:readonly [number,number,'paint'|'steel'][],spiral?:Spiral,fret:[number,number,number][],twin?:number}>
const hex=(s='#8f9194')=>parseInt(s.slice(1),16)
const known=new Map<string,Seats>()
for(const r of rows as unknown as Row[])for(const id of r.ids)known.set(r.route+'/'+id,{
  ring:r.ring?.map(s=>hex(s)),plinth:hex(r.plinth),top:hex(r.top),bands:(r.bands??[]).map(([y,h,c])=>[y,h,hex(c)]),bandTile:r.bandTile,steel:r.steel??[],octagon:!!r.octagon,fan:r.fan??0,stripe:(r.stripe??[]).map(([w,c,m='paint'])=>[w,hex(c),m] as [number,number,'paint'|'steel']),spiral:r.spiral,
  fret:(r.fret??[]).map(([y,h,c])=>[y,h,hex(c)]),twin:r.twin?hex(r.twin):undefined
})
export const plasticSeats=(route:string,id:string)=>known.get(route+'/'+id)

/** Bucket shell facing +z with its pan at y=0, about 0.43 m wide. */
const shell=(()=>{
  const side=[[-.235,.41],[-.2,.25],[-.145,.08],[-.05,.005],[.12,.02],[.21,-.02]],across=[-1,-.55,.55,1]
  const p:number[]=[],i:number[]=[]
  side.forEach(([z,y],n)=>across.forEach(u=>{
    // The rim is rolled forward on the back and upward on the pan.
    const rim=Math.abs(u)===1?1:0,back=n<3?1:0
    p.push(u*(n===0?.17:n===5?.19:.215),y+rim*(1-back)*.045,z+rim*back*.05)
  }))
  for(let n=0;n<side.length-1;n++)for(let m=0;m<across.length-1;m++){
    const a=n*4+m
    i.push(a,a+4,a+1,a+1,a+4,a+5)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(p,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(new Array(p.length/3*2).fill(0),2))
  g.setIndex(i);g.computeVertexNormals()
  return g
})()
const seat=(b:Batch,d:number,x:number,y:number,turn:number,color:number)=>{
  b.place(shell,'paint',d,x,y,1,1,1,color,turn)
}

export const ringRadius=(column:number)=>column+.56
/** Round plinth with a steel rim around a column of the given radius. */
export function ringSeats(b:Batch,s:Seats,ring:number[],d:number,x:number,f:number,column:number){
  const r=ringRadius(column),bare=!ring.length
  b.pole('base',d,x,f+.13,r-.1,.26,s.plinth)
  b.pole('steel',d,x,f+.285,r,.05,bare?s.top:0xa9adae)
  b.pole(bare?'steel':'base',d,x,f+.314,r-.05,.012,s.top)
  if(bare)return
  const n=8
  for(let i=0;i<n;i++){
    const t=2*Math.PI*(i+.5)/n,q=column+.3
    seat(b,d+q*Math.cos(t),x+q*Math.sin(t),f+.4,-t,ring[i%ring.length])
    b.box('steel',d+q*Math.cos(t),x+q*Math.sin(t),f+.355,.09,.08,.09,0x4c4f52)
  }
}

/** Hoehyeon: moulded seats back to back on a bent tube frame. */
export function twinSeats(b:Batch,d:number,x:number,f:number,color:number){
  const n=5,step=.54,half=n*step/2
  for(let i=0;i<n;i++)for(const s of [-1,1]){
    seat(b,d+(i-(n-1)/2)*step,x+s*.36,f+.43,-s*Math.PI/2,color)
  }
  for(const s of [-1,1]){
    b.box('steel',d,x+s*.36,f+.385,.05,.05,half*2,0xb4b7b8)
    b.box('steel',d,x+s*.1,f+.385,.05,.05,half*2,0xb4b7b8)
    for(const o of [-1,1])b.box('steel',d+o*(half-.22),x+s*.4,f+.19,.05,.38,.05,0xb4b7b8)
  }
  b.box('steel',d,x,f+.93,.055,.055,half*2,0xb4b7b8)
  for(const o of [-1,1]){
    b.box('steel',d+o*half,x,f+.66,.055,.55,.055,0xb4b7b8)
    b.box('steel',d+o*(half-.22),x,f+.04,.86,.05,.05,0xb4b7b8)
  }
  b.face('shadow',d,x,f+.03,1.7,half*2+.5,0,0xffffff,-Math.PI/2)
}

/** Eight-sided prism of height 1 and corner radius 1, with flat faces. U runs
 * once around the sides and V up. The underside is left out. */
const prism=(top:number)=>{
  const p:number[]=[],uv:number[]=[],i:number[]=[]
  const at=(k:number,r:number)=>[r*Math.sin((k+.5)*Math.PI/4),r*Math.cos((k+.5)*Math.PI/4)]
  for(let k=0;k<8;k++){
    const n=p.length/3
    for(const [j,y,r] of [[k,-.5,1],[k+1,-.5,1],[k+1,.5,top],[k,.5,top]]){
      const [x,z]=at(j,r)
      p.push(x,y,z);uv.push(j/8,y+.5)
    }
    i.push(n,n+1,n+2,n,n+2,n+3)
  }
  const c=p.length/3
  for(let k=0;k<8;k++){const [x,z]=at(k,top);p.push(x,.5,z);uv.push(0,1)}
  for(let k=1;k<7;k++)i.push(c,c+k,c+k+1)
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(p,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  g.setIndex(i);g.computeVertexNormals()
  return g
}
export const eight=prism(1)
const taper=prism(.62)
export const stoneKey='stone-post'
export const fanKey='slat-fan'
export const spiralKeys={steps:'post-steps',bands:'post-bands'} as const
export const fretKey='post-fret'
export const seatKeys:readonly string[]=[stoneKey,fanKey,fretKey,spiralKeys.steps,spiralKeys.bands]
/** Surfaces calls this on the first request for one of the column parts. */
export function seatMaterials(kit:Surfaces,key:string){
  if(key===fanKey)return fanMaterial(kit)
  if(key===fretKey)return fretMaterial(kit)
  if(key===spiralKeys.steps)return spiralMaterial(kit,key,36,16,(i,j)=>(i+j)%18<1?'#b9764e':'#d6d7a2')
  if(key===spiralKeys.bands)return spiralMaterial(kit,key,48,20,(i,j)=>(i+j*2)%12<6?'#6f6c68':'#aaa59d')
  stoneMaterial(kit)
}
/** One sheet goes once around the column and from its foot to its head.
 * Daehwa: yellow-green tiles with brown ones in steps. Express Bus Terminal:
 * grey bands of narrow stone. Tile sizes are estimates. */
function spiralMaterial(kit:Surfaces,key:string,columns:number,rows:number,tone:(i:number,j:number)=>string){
  const map=kit.keep(canvasMap(columns*16,rows*32,(c,w,h)=>{
    c.fillStyle='#55534c';c.fillRect(0,0,w,h)
    // The top row of the canvas is the head of the column.
    for(let i=0;i<columns;i++)for(let j=0;j<rows;j++){
      c.fillStyle=tone(i,j);c.fillRect(i*16+1,h-(j+1)*32+1,14,30)
      // Every other upright row starts half a stone higher.
      if(key===spiralKeys.bands&&i%2){
        c.fillStyle='#55534c';c.fillRect(i*16,h-(j+1)*32-16,16,32)
        c.fillStyle=tone(i+1,j);c.fillRect(i*16+1,h-(j+1)*32-15,14,30)
        if(!j){c.fillStyle=tone(i+1,-1+12);c.fillRect(i*16+1,h-15,14,15)}
      }
    }
  }))
  kit.set(key,new T.MeshStandardMaterial({map,roughness:.34}))
}
/** Dongguk University: a meander in light relief on the brown tiles. */
function fretMaterial(kit:Surfaces){
  const map=kit.keep(canvasMap(1536,128,(c,w,h)=>{
    c.fillStyle='#8a7862';c.fillRect(0,0,w,h)
    c.strokeStyle='#3b3029';c.lineWidth=2
    for(let x=0;x<w;x+=24){c.beginPath();c.moveTo(x,0);c.lineTo(x,h);c.stroke()}
    c.strokeStyle='#ffffff';c.lineWidth=11;c.lineJoin='miter'
    for(let x=0;x<w;x+=192){
      c.beginPath()
      for(const [i,[u,v]] of [[0,118],[70,118],[70,42],[28,42],[28,78]].entries())i?c.lineTo(x+u,v):c.moveTo(x+u,v)
      c.stroke();c.beginPath()
      for(const [i,[u,v]] of [[0,10],[112,10],[112,118],[192,118]].entries())i?c.lineTo(x+u,v):c.moveTo(x+u,v)
      c.stroke();c.beginPath()
      for(const [i,[u,v]] of [[112,42],[166,42],[166,82]].entries())i?c.lineTo(x+u,v):c.moveTo(x+u,v)
      c.stroke();c.beginPath();c.moveTo(x+112,10);c.lineTo(x+192,10);c.stroke()
    }
  }))
  kit.set(fretKey,new T.MeshStandardMaterial({map,roughness:.5}))
}
/** Hansung University: aluminium slats spread around every column under the
 * open ceiling void, tied by three hoops. */
function fanMaterial(kit:Surfaces){
  const map=kit.keep(canvasMap(512,512,(c,w)=>{
    const m=w/2
    c.clearRect(0,0,w,w)
    c.fillStyle='#4b453d';c.beginPath();c.arc(m,m,m-2,0,Math.PI*2);c.fill()
    c.strokeStyle='#d6cfbf'
    for(let k=0;k<48;k++){
      const t=Math.PI*2*k/48
      // Slats keep their width, so the dark gaps open outwards.
      c.lineWidth=11;c.beginPath();c.moveTo(m+80*Math.cos(t),m+80*Math.sin(t));c.lineTo(m+(m-6)*Math.cos(t),m+(m-6)*Math.sin(t));c.stroke()
    }
    c.strokeStyle='#e4dfd2';c.lineWidth=7
    for(const r of [104,178,m-7]){c.beginPath();c.arc(m,m,r,0,Math.PI*2);c.stroke()}
  }))
  kit.set(fanKey,new T.MeshStandardMaterial({map,alphaTest:.5,roughness:.6}))
}
/** One dressed block to a face and eleven courses to a column. */
function stoneMaterial(kit:Surfaces){
  const map=kit.keep(canvasMap(256,128,(c,w,h)=>{
    c.fillStyle='#3f3d3a';c.fillRect(0,0,w,h)
    c.fillStyle='#d9d8d4';c.fillRect(5,4,w-10,h-8)
    const rng=random(327)
    for(let n=0;n<1500;n++){c.fillStyle=n%2?'#fff3':'#4443';c.fillRect(5+rng()*(w-14),4+rng()*(h-11),2.5,2.5)}
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping;map.repeat.set(8,11)
  kit.set(stoneKey,new T.MeshStandardMaterial({map,roughness:.62}))
}
export const stoneRadius=.51
/** Gyeongbokgung: eight-sided stone column below a wide cream board. */
export function stoneColumn(b:Batch,d:number,x:number,f:number,top:number,color:number){
  const r=stoneRadius/Math.cos(Math.PI/8)
  b.place(eight,stoneKey,d,x,(f+top)/2,r,top-f,r,color)
  b.place(eight,'steel',d,x,f+.045,r+.012,.09,r+.012,0xa9a79f)
  b.box('paint',d,x,top-.07,1.5,.1,1.5,0xcdc9ae)
}
/** Gyeongbokgung: eight-sided stone seat with a timber rim and backrest. */
export function octagonBench(b:Batch,d:number,x:number,f:number){
  const ring=(shape:T.BufferGeometry,key:string,y:number,r:number,h:number,c:number)=>b.place(shape,key,d,x,f+y,r,h,r,c)
  ring(eight,'steel',.04,.86,.08,0x9b9d9e)
  ring(eight,'base',.22,.84,.28,0xd9d5ca)
  ring(eight,'paint',.4,1.06,.08,0x6b3123)
  ring(eight,'base',.442,.84,.012,0xd9cfb8)
  ring(taper,'paint',.66,.46,.42,0x6b3123)
  b.pole('steel',d,x,f+1.5,.035,1.3,0xb9bcbd)
}

/** Stations of lines 3 and 4 whose benches are plain timber slabs without a
 * back, by colour. Read from the platform photographs. */
export const slabSeats:Readonly<Record<string,number>>={
  'K3/309':0xa86a3a,'K3/310':0xb0703c,'K3/311':0xc08a4c,'K3/312':0xb0703c,'K3/313':0xb0703c,'K3/318':0xb0703c,'K3/329':0xb07a45,'K3/349':0x6a4632,'K4/433':0x8a4f30,'K4/439':0xb9673a,
  'K3/315':0x8a4a34,'K4/415':0x9a7446,'K3/316':0x8d4630,'K3/317':0xc08a4c,'K4/437':0xb98a55,'K4/438':0xb87f45,'K4/441':0xb98a55,'K4/453':0xb9552f,'K3/314':0x5b3d2e,'K4/423':0x7a4f30,'K4/447':0xb98a52,'K4/446':0xc0632c,'K4/416':0x6a4634,'K4/421':0xc3c7c9,'K4/449':0x7c4430,'K4/456':0x9a5a3a
}

/** Wall benches that are neither moulded seats nor timber: white slabs between
 * bent steel arms beside white stone blocks, and a long black granite settle. */
const wallSeats:Readonly<Record<string,'arms'|'granite'>>={'K4/413':'arms','K4/414':'granite'}
/** Benches with a frame of their own, read from the photographs in
 * docs/seoul-line34-platforms.md. Sizes are estimates.
 * `loop`: slab between flat steel loops, `arms` of them, `rise` above the seat.
 * `stone`: planks between two granite blocks. `iron`: slatted seat and back
 * between cast ends. `logs`: plank on two log trestles. `fold`: one sheet bent
 * down to the floor at both ends. `slats`: cross slats on a steel rail.
 * `cubes`: two grey boxes. `ledge`: a long stone shelf along the wall.
 * `steps`: granite slabs on a low settle that runs along the wall. */
type Frame={kind:'loop',seat:number,frame:number,arms:number,rise:number}|{kind:'stone'|'iron'|'logs'|'fold'|'slats'|'cubes'|'ledge'|'box'|'steps',seat:number,frame:number}
const frames:Readonly<Record<string,Frame>>={
  'K4/405':{kind:'loop',seat:0xa06a42,frame:0x9da1a3,arms:2,rise:.09},'K4/406':{kind:'loop',seat:0xb0885a,frame:0x9da1a3,arms:2,rise:.09},'K4/408':{kind:'loop',seat:0xb88f60,frame:0x9da1a3,arms:2,rise:.09},
  'K4/418':{kind:'loop',seat:0xc4c4c2,frame:0xcfcfcd,arms:2,rise:.2},'K4/427':{kind:'loop',seat:0xd8d8d4,frame:0x6d7072,arms:3,rise:.24},'K4/434':{kind:'loop',seat:0xa8a9a8,frame:0x7c8082,arms:2,rise:.24},
  'K3/343':{kind:'stone',seat:0x9c7448,frame:0xa9a8a0},'K3/344':{kind:'stone',seat:0x9a6e42,frame:0xc3c0b6},'K4/409':{kind:'stone',seat:0x7d4430,frame:0x8b857a},
  'K3/341':{kind:'iron',seat:0x33241f,frame:0x26211f},'K3/346':{kind:'iron',seat:0x33363a,frame:0x4d4335},
  'K4/410':{kind:'logs',seat:0xc0853f,frame:0xa8632c},'K4/450':{kind:'box',seat:0x8a6248,frame:0xc7a988},'K4/422':{kind:'fold',seat:0xb0622f,frame:0xb0622f},
  'K3/347':{kind:'slats',seat:0x8f6240,frame:0x8f9395},'K4/420':{kind:'steps',seat:0x3a3a3d,frame:0x232326},'K4/436':{kind:'ledge',seat:0xb3b3b0,frame:0x3a3b3d},'K3/352':{kind:'cubes',seat:0xb4b6b3,frame:0x7d807e},'K3/350':{kind:'cubes',seat:0xc4bfb4,frame:0x8b867c}
}
function framedSeat(b:Batch,{kind,seat,frame,...o}:Frame,d:number,x:number,s:number,f:number){
  let long=1.9
  if(kind==='loop'){
    const {arms,rise}=o as {arms:number,rise:number},top=.45+rise
    b.box('paint',d,x,f+.42,.44,.05,long-.1,seat)
    b.box('steel',d,x,f+.375,.36,.04,long-.1,frame)
    for(let i=0;i<arms;i++){
      const at=d+(i/(arms-1)-.5)*long,end=!i||i===arms-1,from=end?0:.44
      b.box('steel',at,x,f+top,.5,.03,.08,frame)
      for(const q of [-.235,.235])b.box('steel',at,x+q,f+(from+top)/2,.03,top-from,.08,frame)
      if(end)b.box('steel',at,x,f+.015,.5,.03,.08,frame)
    }
  }else if(kind==='stone'){
    long=2.1
    for(const q of [-.13,.13])b.box('paint',d,x+q,f+.4,.24,.09,1.5,seat)
    for(const q of [-.92,.92])b.box('base',d+q,x,f+.24,.52,.48,.36,frame)
  }else if(kind==='iron'){
    for(const q of [-.18,-.06,.06,.18])b.box('paint',d,x-s*q,f+.43,.095,.035,1.7,seat)
    for(const [q,y] of [[.25,.54],[.275,.66],[.3,.78],[.325,.9]] as const)b.box('paint',d,x+s*q,f+y,.03,.095,1.7,seat)
    for(const q of [-.83,.83]){
      b.box('steel',d+q,x-s*.21,f+.32,.05,.64,.05,frame)
      b.box('steel',d+q,x+s*.26,f+.46,.05,.92,.05,frame)
      b.box('steel',d+q,x,f+.64,.5,.04,.06,frame)
      b.box('steel',d+q,x,f+.39,.44,.05,.05,frame)
    }
  }else if(kind==='logs'){
    b.box('paint',d,x,f+.43,.46,.09,long,seat)
    for(const q of [-.55,.55]){
      b.box('paint',d+q,x,f+.1,.62,.2,.2,frame)
      b.box('paint',d+q,x,f+.29,.3,.19,.18,frame)
    }
  }else if(kind==='box'){
    // Timber top on one wooden box.
    for(const q of [-.15,0,.15])b.box('paint',d,x+q,f+.42,.135,.05,long,seat)
    b.box('paint',d,x,f+.2,.4,.39,.95,frame)
    b.box('paint',d,x,f+.025,.44,.05,1,seat)
  }else if(kind==='fold'){
    b.box('paint',d,x,f+.43,.46,.045,long,seat)
    for(const q of [-.94,.94])b.box('paint',d+q,x,f+.21,.46,.41,.045,seat)
  }else if(kind==='slats'){
    for(let i=0;i<12;i++)b.box('paint',d+(i-5.5)*.158,x,f+.41+.0011*(i-5.5)**2,.5,.05,.11,seat)
    b.box('steel',d,x,f+.35,.1,.05,1.8,frame)
    for(const q of [-.62,.62])b.box('steel',d+q,x,f+.17,.3,.34,.05,frame)
  }else if(kind==='steps'){
    long=4.4
    b.box('steel',d,x+s*.24,f+.19,.42,.38,long,frame)
    for(const q of [-1.44,0,1.44])b.box('steel',d+q,x+s*.17,f+.41,.52,.06,1.02,seat)
  }else if(kind==='ledge'){
    long=5.2
    b.box('paint',d,x+s*.12,f+.4,.5,.1,long,seat)
    b.box('paint',d,x+s*.18,f+.23,.36,.24,long-.06,seat)
    b.box('rubber',d,x+s*.2,f+.055,.32,.11,long-.06,frame)
  }else for(const q of [-.48,.48]){
    b.box('paint',d+q,x,f+.21,.42,.42,.9,seat)
    b.box('rubber',d+q,x,f+.425,.05,.012,.6,frame)
  }
  b.face('shadow',d,x,f+.03,1.25,long+1.1,0,0xffffff,-Math.PI/2)
}
/** Moulded seats on a low ledge at the windows of the raised platforms. */
const windowSeats:Readonly<Record<string,readonly number[]>>={
  'K4/411':[0x2f8a55,0xb63a34,0x2f8a55,0xb63a34,0x2c62a8,0x2c62a8],'K4/412':[0x2f9a55,0x2f9a55,0xc0342f,0xc0342f,0xe3b521,0xe3b521]
}
export const windowSeat=(station:string)=>station in windowSeats
/** `s` points from the seat to the wall behind it. */
export function wallSeat(b:Batch,station:string,d:number,x:number,s:number,f:number){
  const row=windowSeats[station]
  if(row){
    b.box('base',d,x,f+.17,.46,.34,row.length*.52+.1,0xc3bfb4)
    row.forEach((color,i)=>{
      const at=d+(i-(row.length-1)/2)*.52
      b.box('steel',at,x,f+.365,.09,.06,.09,0x4c4f52)
      seat(b,at,x,f+.41,-s*Math.PI/2,color)
    })
    b.face('shadow',d,x,f+.03,1.2,row.length*.52+.7,0,0xffffff,-Math.PI/2)
    return true
  }
  const framed=frames[station]
  if(framed){framedSeat(b,framed,d,x,s,f);return true}
  const kind=wallSeats[station]
  if(!kind)return false
  if(kind==='granite'){
    b.box('steel',d,x,f+.21,.5,.42,2.9,0x2b2e30)
    b.box('steel',d,x+s*.23,f+.66,.05,.5,2.9,0x232628)
    for(const o of [-1.42,-.71,0,.71,1.42])b.box('steel',d+o,x-s*.02,f+.45,.44,.06,.05,0x1b1d1f)
  }else{
    b.box('base',d-1,x,f+.42,.44,.05,1.8,0xe2e2de)
    for(const o of [-1.9,-1.3,-.7,-.1]){
      const end=o===-1.9||o===-.1
      b.box('steel',d+o,x,f+.68,.46,.05,.05,0x6d7274)
      for(const q of [-.22,.22])b.box('steel',d+o,x+q,f+(end?.34:.55),.05,end?.68:.26,.05,0x6d7274)
      if(end)b.box('steel',d+o,x,f+.025,.46,.05,.05,0x6d7274)
    }
    for(const [o,l] of [[.65,.8],[1.95,1.4]] as const){
      b.box('base',d+o,x,f+.24,.5,.42,l,0xe6e4df)
      b.box('rubber',d+o,x,f+.015,.46,.03,l-.06,0x3a3c3d)
    }
    b.box('rubber',d+1.15,x,f+.2,.42,.34,.2,0x3a3d3f)
  }
  b.face('shadow',d,x,f+.03,1.4,5,0,0xffffff,-Math.PI/2)
  return true
}
