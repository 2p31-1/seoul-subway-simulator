import {Vector3 as V,ShapeUtils,Vector2} from 'three'
import {random,type Batch} from '../geometry.ts'
import type {Clearance} from '../clearance.ts'
import type {SeoulLand} from '../seoul-land.ts'
import {tree} from '../seoul-facades.ts'
import {pavement} from '../seoul-landmarks.ts'
import {beds,decks,footbridge,groves,plazas,ponds,stairs,walks,irisTile,within,type XY} from './iris-garden-map.ts'

// Seoul Iris Garden, east of Dobongsan station. Paths, ponds and the park
// edge follow the map; hedge, tree and boardwalk sizes are estimates from
// the April aerial and ground photographs.
function away(line:readonly XY[],x:number,z:number,closed=false){
  let r=Infinity
  for(let i=closed?0:1;i<line.length;i++){
    const [a,b]=line[(i||line.length)-1],[c,d]=line[i],dx=c-a,dz=d-b
    const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
    r=Math.min(r,Math.hypot(x-a-t*dx,z-b-t*dz))
  }
  return r
}
const clearOfWalks=(x:number,z:number,r:number)=>walks.every(p=>away(p.line,x,z)>r+p.width/2)&&
  decks.every(p=>away(p,x,z)>r+1.1)&&plazas.every(p=>!within(p,x,z))&&
  [footbridge,stairs].every(p=>away(p,x,z)>r+1.4)
const clearOfPonds=(x:number,z:number,r:number)=>ponds.every(p=>!within(p,x,z)&&away(p,x,z,true)>r)

// Short pieces, so that a strip bends with the ground it lies on.
function pieces(line:readonly XY[],step:number,put:(a:XY,b:XY)=>void,closed=false){
  for(let i=closed?0:1;i<line.length;i++){
    const [a,b]=line[(i||line.length)-1],[c,d]=line[i]
    const n=Math.max(1,Math.ceil(Math.hypot(c-a,d-b)/step))
    for(let k=0;k<n;k++)put([a+(c-a)*k/n,b+(d-b)*k/n],[a+(c-a)*(k+1)/n,b+(d-b)*(k+1)/n])
  }
}

// The lift tower at the south walk and the level bridge from it to the
// hillside above the tunnel mouth. The deck height is an estimate from the
// ground at the far end, which the photographs show it meeting.
function crossing(b:Batch,land:SeoulLand){
  const end=footbridge[footbridge.length-1],[x,z]=footbridge[0]
  const deck=Math.max(40.4,pavement(land,end[0],end[1])+.12),grey=0xa9aba8,rail=0xc7cbca,teal=0x3f7f78
  const slab=(a:V,c:V,width:number,depth:number)=>{
    const l=Math.hypot(c.x-a.x,c.z-a.z)||1,dx=(c.z-a.z)/l*width/2,dz=(a.x-c.x)/l*width/2
    const side=(s:number,p:V,y:number)=>new V(p.x+s*dx,p.y+y,p.z+s*dz)
    b.quad('cement',side(1,a,0),side(-1,a,0),side(-1,c,0),side(1,c,0),grey,2.4)
    b.quad('cement',side(-1,a,-depth),side(1,a,-depth),side(1,c,-depth),side(-1,c,-depth),0x7b7d7a,2.4)
    b.quad('cement',side(-1,a,0),side(-1,a,-depth),side(-1,c,-depth),side(-1,c,0),grey,2.4)
    b.quad('cement',side(1,c,0),side(1,c,-depth),side(1,a,-depth),side(1,a,0),grey,2.4)
    for(const s of [-1,1]){
      for(const h of [.12,.6,1.1])b.rod('steel',side(s*.94,a,h),side(s*.94,c,h),.028,rail,.056)
      const n=Math.max(1,Math.round(l/2))
      for(let k=0;k<=n;k++){
        const p=side(s*.94,a.clone().lerp(c,k/n),0)
        b.rod('steel',p,new V(p.x,p.y+1.1,p.z),.032,rail,.064)
      }
    }
  }
  const [mid]=footbridge.slice(1)
  slab(new V(x,deck,z),new V(mid[0],deck,mid[1]),2.6,.7)
  slab(new V(mid[0],deck,mid[1]),new V(end[0],deck,end[1]),2.6,.7)
  const px=x+(mid[0]-x)*.42,pz=z+(mid[1]-z)*.42,foot=pavement(land,px,pz)-.4
  b.block('cement',px,(foot+deck-.7)/2,pz,.9,deck-.7-foot,.9,grey,.63)
  // Stairs fall evenly over their mapped length.
  const run=[0]
  for(let k=1;k<stairs.length;k++)run.push(run[k-1]+Math.hypot(stairs[k][0]-stairs[k-1][0],stairs[k][1]-stairs[k-1][1]))
  const last=stairs[stairs.length-1],low=pavement(land,last[0],last[1])+.08
  const step=(k:number)=>new V(stairs[k][0],deck+(low-deck)*run[k]/run[run.length-1],stairs[k][1])
  for(let k=1;k<stairs.length;k++){
    slab(step(k-1),step(k),1.5,.28)
    const p=step(k),y=pavement(land,p.x,p.z)-.4
    if(p.y-y>1.2)b.block('steel',p.x,(y+p.y-.28)/2,p.z,.2,p.y-.28-y,.2,0x8c918f)
  }
  // Glazed shaft in a teal frame under a white cap.
  const yaw=Math.atan2(mid[0]-x,mid[1]-z),c=Math.cos(yaw),n=Math.sin(yaw)
  const cx=x-2.1*n,cz=z-2.1*c,base=pavement(land,cx,cz)-.3,top=deck+3.5
  b.block('glass',cx,(base+top)/2,cz,2.5,top-base,2.5,0x8fc4bd,yaw)
  b.block('base',cx,(base+top)/2,cz,1.1,top-base,1.1,0x5b6f6c,yaw)
  for(const s of [-1,1])for(const t of [-1,1])
    b.block('base',cx+1.25*(s*c+t*n),(base+top)/2,cz+1.25*(t*c-s*n),.18,top-base,.18,teal,yaw)
  for(let y=base+.4;y<top;y+=2.4)b.block('base',cx,y,cz,2.62,.14,2.62,teal,yaw)
  b.block('base',cx,top+.2,cz,3,.42,3,0xe9ebe8,yaw)
}

export function irisGarden(b:Batch,land:SeoulLand,i:number,j:number,envelope:Clearance){
  const x0=i*250,z0=j*250
  if(!irisTile(x0,z0,250))return
  const mine=(x:number,z:number)=>x>=x0&&x<x0+250&&z>=z0&&z<z0+250
  const at=(x:number,z:number,h:number)=>new V(x,pavement(land,x,z)+h,z)
  const strip=(key:string,line:readonly XY[],width:number,h:number,color:number,closed=false)=>
    pieces(line,6,([x,z],[u,v])=>{
      if(!mine((x+u)/2,(z+v)/2)||ponds.some(p=>within(p,(x+u)/2,(z+v)/2)))return
      const l=Math.hypot(u-x,v-z)||1,dx=(v-z)/l*width/2,dz=(x-u)/l*width/2
      // Overlap by a hand so the bends do not open.
      const ex=(u-x)/l*.12*width,ez=(v-z)/l*.12*width
      b.quad(key,at(x-ex+dx,z-ez+dz,h),at(x-ex-dx,z-ez-dz,h),at(u+ex-dx,v+ez-dz,h),at(u+ex+dx,v+ez+dz,h),color,2.4)
    },closed)
  const hedge=(line:readonly XY[],color:number,w=.85,h=.62,closed=true)=>pieces(line,5,([x,z],[u,v])=>{
    const cx=(x+u)/2,cz=(z+v)/2
    if(!mine(cx,cz)||!clearOfWalks(cx,cz,.2)||!clearOfPonds(cx,cz,.3))return
    b.block('rubber',cx,pavement(land,cx,cz)+h/2-.06,cz,w,h+.12,Math.hypot(u-x,v-z)+w*.4,color,Math.atan2(u-x,v-z))
  },closed)
  const flat=(key:string,ring:readonly XY[],y:number|undefined,h:number,color:number)=>{
    const shape=ring.map(([x,z])=>new Vector2(x,z))
    for(const [p,q,r] of ShapeUtils.triangulateShape(shape,[])){
      const c=[ring[p],ring[r],ring[q]].map(([x,z])=>y===undefined?at(x,z,h):new V(x,y,z))
      b.quad(key,c[0],c[1],c[2],c[2],color,2.4)
    }
  }
  walks.forEach(({line,width,color},n)=>strip('paving-open',line,width,.05+n%4*.006,color))
  for(const ring of plazas){
    if(mine(ring[0][0],ring[0][1]))flat('paving-open',ring,undefined,.075,0xc99a88)
    strip('paving-open',ring,.7,.09,0xe0d7c9,true)
  }
  // The gate plaza has seven white rays from its centre.
  for(let k=0;k<7;k++){
    const a=k*Math.PI*2/7,c=Math.cos(a),n=Math.sin(a)
    strip('paving-open',[[6274.5+c*2,-13708.5+n*2],[6274.5+c*10.6,-13708.5+n*10.6]],.6,.09,0xe0d7c9)
  }
  for(const bed of beds){
    const [x,z]=bed.ring[0]
    if(mine(x,z))flat('stone',bed.ring,undefined,.035,bed.soil)
    hedge(bed.ring,0x66752f)
    if(bed.bloom)hedge(bed.bloom,0xb8478f,1.7,.7,false)
  }
  for(const pond of ponds){
    // The ground is a 32 m mesh. Hold the sheet just above its highest
    // point inside the bank and close the rim with stones.
    const level=Math.max(...pond.map(([x,z])=>pavement(land,x,z)))+.05
    if(mine(pond[0][0],pond[0][1]))flat('chrome',pond,level,0,0x46524a)
    // The avenue crosses the narrows on a level slab.
    for(const {line,width,color} of walks)if(width>5)pieces(line,3,([x,z],[u,v])=>{
      const cx=(x+u)/2,cz=(z+v)/2
      if(mine(cx,cz)&&within(pond,cx,cz))b.block('cement',cx,level-.1,cz,width+.5,.5,Math.hypot(u-x,v-z)+1.6,color,Math.atan2(u-x,v-z))
    })
    const rng=random(Math.round(pond[0][0]*7-pond[0][1]))
    pieces(pond,2.6,([x,z],[u,v])=>{
      const s=.55+rng()*.5,cx=(x+u)/2,cz=(z+v)/2,y=pavement(land,cx,cz)
      if(mine(cx,cz))b.block('stone',cx,(y-.4+level+.12)/2,cz,s+.35,level+.52-y,Math.hypot(u-x,v-z)+.3,rng()<.5?0x8d8a80:0x77806a,Math.atan2(u-x,v-z)+rng()*.3-.15)
      // Irises and reeds stand in the shallows, thicker on some banks.
      const dx=v-z,dz=x-u,l=Math.hypot(dx,dz)||1,side=within(pond,cx+dx/l*.5,cz+dz/l*.5)?1:-1
      const thick=Math.sin(cx*.11)+Math.sin(cz*.09)>-.2?.85:.25
      for(let k=0;k<2;k++){
        const d=(1.1+k*1.3+rng()*.7)*side/l,px=cx+dx*d,pz=cz+dz*d
        if(rng()<thick&&mine(px,pz)&&within(pond,px,pz))
          b.block('rubber',px,level+.24,pz,.7+rng()*.8,.5+rng()*.35,1.3+rng()*1.3,rng()<.5?0x6d8439:0x82934a,rng()*3)
      }
    },true)
  }
  const timber=0x5a4638
  for(const line of decks){
    const top=Math.max(...line.map(([x,z])=>pavement(land,x,z)))+.42
    pieces(line,4,([x,z],[u,v])=>{
      const cx=(x+u)/2,cz=(z+v)/2,l=Math.hypot(u-x,v-z),yaw=Math.atan2(u-x,v-z)
      if(!mine(cx,cz)||l<.1)return
      b.block('base',cx,top-.09,cz,2.2,.18,l+.5,0x7a6350,yaw)
      for(const s of [-1,1]){
        const x0=cx+s*1.04*Math.cos(yaw),z0=cz-s*1.04*Math.sin(yaw)
        for(const h of [.42,.72,1.04])b.block('base',x0,top+h,z0,.07,.07,l+.1,timber,yaw)
        b.block('base',x0,top-.05,z0,.12,2.2,.12,timber,yaw)
      }
    })
  }
  if(mine(footbridge[0][0],footbridge[0][1]))crossing(b,land)
  // The tree cards need the same clearances as every other planting.
  const plant=(x:number,z:number,h:number,w:number,rng:()=>number)=>{
    if(!mine(x,z)||!land.plantingClear(x,z,w)||land.onTrack(x,z,w,w,0)||
      envelope.floor(x,z,w,w,0)!==-Infinity||!clearOfWalks(x,z,.7)||!clearOfPonds(x,z,.8))return
    tree(b,x,pavement(land,x,z),z,h,rng,w)
  }
  for(const grove of groves){
    const [a,c,u,v]=grove.ring.reduce((r,[x,z])=>
      [Math.min(r[0],x),Math.min(r[1],z),Math.max(r[2],x),Math.max(r[3],z)],[Infinity,Infinity,-Infinity,-Infinity])
    for(let m=0;a+m*grove.pitch<u;m++)for(let n=0;c+n*grove.pitch<v;n++){
      const rng=random(m*7919+n*104729+Math.round(a*13+c))
      const x=a+(m+.15+rng()*.7)*grove.pitch,z=c+(n+.15+rng()*.7)*grove.pitch
      if(!within(grove.ring,x,z))continue
      const h=grove.height*(.8+rng()*.4)
      plant(x,z,h,h*grove.spread*(.85+rng()*.3),rng)
    }
  }
}
