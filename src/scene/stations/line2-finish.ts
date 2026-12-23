import * as T from 'three'
import type {Course,Platform} from '../../course.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import {random} from '../geometry.ts'

// Line 2 opened its elevated stations between 1980 and 1984 to one plan:
// a tiled dado, a band of bronze windows, louvres or cream cladding, and
// a single gable over both tracks. Finishes were read from photographs.
// Links, and what was estimated, are in docs/seoul-elevated-platforms.md.
export type Elevated={
  brick:number            // glazed dado tile
  upright?:boolean        // tiles laid on end
  stone?:boolean          // large stone slabs in place of tile
  accent?:number          // coloured figure in the tiles
  sill:number,head:number // window band above the platform floor
  pane?:number            // height of a low row of sliding sashes
  sash:number
  cladding:number,louvre?:[from:number,to:number,color:number]
  post:number,round?:boolean
  beam:number,deck:number
  light:'ridge'|'aisle'|'patch',slit:number
  floor:'terrazzo'|'herringbone'|'lattice'|'slabs',paving:number,border?:number
  seat:'shells'|'plank'|'tiled'|'metal'
  gates?:boolean          // platform gates of half height
  vendor?:number          // bay with a drinks machine
}
const finishes:Record<string,Elevated>={
  '210':{brick:0xccd8b6,sill:1.17,head:2.6,sash:0x3b3129,cladding:0x8d8f83,louvre:[2.68,4.02,0x5a4d41],
    post:0xd3d3c2,beam:0xc9c4b2,deck:0x5a6b64,light:'ridge',slit:1.24,floor:'herringbone',paving:0xa0938b,border:0x8d9095,seat:'plank',vendor:26},
  '213':{brick:0xc6d7bd,sill:1.17,head:2.58,sash:0x3b3230,cladding:0xe4e3d8,louvre:[3.3,4.1,0x55504a],
    post:0xd7e2d4,beam:0xc1cbb8,deck:0x4c5856,light:'ridge',slit:.36,floor:'terrazzo',paving:0xa39d92,seat:'shells',vendor:8},
  '214':{brick:0xf0e6cb,sill:1.17,head:2.62,sash:0x352d2a,cladding:0xe9e6da,
    post:0xc6d2d0,beam:0xc3c5b8,deck:0x49565c,light:'ridge',slit:.36,floor:'terrazzo',paving:0xa8a49c,seat:'shells',gates:true,vendor:20},
  '215':{brick:0xe5cb98,sill:1.17,head:2.6,sash:0x3e3431,cladding:0xe8e5d9,
    post:0xcfd9d0,beam:0xbfc6b8,deck:0x4b5658,light:'ridge',slit:.42,floor:'terrazzo',paving:0x9d988f,seat:'shells',vendor:26},
  '231':{brick:0xa6938c,stone:true,sill:1.04,head:3.45,pane:.66,sash:0xb3b8b4,cladding:0xb9aba5,
    post:0xada09a,round:true,beam:0xb4b9b7,deck:0x7f8584,light:'patch',slit:.1,floor:'slabs',paving:0x868c8a,seat:'metal'},
  '232':{brick:0xa3c3ce,upright:true,accent:0x7396c4,sill:1.12,head:2.52,sash:0x44342b,cladding:0x837f77,louvre:[2.62,3.86,0x7b776f],
    post:0x2b8263,beam:0x2f7d5d,deck:0x3f4343,light:'aisle',slit:.1,floor:'terrazzo',paving:0x8f8a83,seat:'plank'},
  '233':{brick:0xf0ebdc,accent:0xc4642f,sill:1.12,head:2.5,sash:0x352f2c,cladding:0x9a978d,louvre:[2.6,3.86,0x918d82],
    post:0xe3e4d8,beam:0xc2c0b3,deck:0x3e4141,light:'aisle',slit:.1,floor:'lattice',paving:0xdedad4,seat:'tiled',vendor:14}
}
export function elevated(c:Course,st:Platform):Elevated|undefined{
  return c.line.code==='K2'?finishes[st.stop.code]:undefined
}

// Hanyang University, Seongsu, Konkuk University, Yongdap and Sindap have
// shells of their own but share the floor and signs. Seongsu's door heads are bare metal.
type Look=Pick<Elevated,'floor'|'paving'|'border'|'gates'>&{bare?:boolean}
const others:Record<string,Look>={
  '209':{floor:'terrazzo',paving:0x998b79},
  '211':{floor:'terrazzo',paving:0x9f8d77,bare:true},
  '212':{floor:'terrazzo',paving:0x8b8983},
  '211-1':{floor:'terrazzo',paving:0xafb1b1},
  '211-2':{floor:'terrazzo',paving:0x9d9a95}
}
export function lineTwoLook(c:Course,st:Platform):Look|undefined{
  return elevated(c,st)??(/^K2S?$/.test(c.line.code)?others[st.stop.code]:undefined)
}

// Half length of the ticket hall below the platforms.
export const lineTwoHall=49
// The stairs hug the outer wall. Offsets run inwards from the wall face.
export const stairOffset=1.36,stairHalf=1.08
export const stairAxis=(left:number,right:number,fence:number)=>
  fence<0?left+stairOffset:right-stairOffset

type Paint=(p:CanvasRenderingContext2D,w:number,h:number)=>void
// Canvas u is the profile direction of a sweep and v the chainage.
const paints:Record<string,Paint>={
  // Running bond, eight courses. Tiles 0.24 by 0.115 m, joints left dark.
  brick(p,w,h){
    const rng=random(210)
    p.fillStyle='#5d5b55';p.fillRect(0,0,w,h)
    for(let i=0;i<8;i++)for(let j=-1;j<4;j++){
      const v=Math.round(229+23*rng())
      p.fillStyle=`rgb(${v},${v},${v-3})`
      p.fillRect(i*32+2,j*64+(i%2?32:0)+2,28,60)
      p.fillStyle='#ffffff30';p.fillRect(i*32+25,j*64+(i%2?32:0)+4,3,56)
    }
  },
  upright(p,w,h){
    const rng=random(232)
    p.fillStyle='#75807f';p.fillRect(0,0,w,h)
    for(let j=0;j<8;j++)for(let i=-1;i<4;i++){
      const v=Math.round(222+29*rng())
      p.fillStyle=`rgb(${v},${v},${v})`
      p.fillRect(i*64+(j%2?32:0)+2,j*32+2,60,28)
    }
  },
  terrazzo(p,w,h){
    const rng=random(213)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      const v=Math.round(226+16*rng())
      p.fillStyle=`rgb(${v},${v-1},${v-5})`;p.fillRect(i*64,j*64,64,64)
    }
    for(let i=0;i<5200;i++){
      p.fillStyle=rng()>.44?'#8b857a66':'#ffffff80'
      p.fillRect(rng()*w,rng()*h,1+rng()*1.4,1+rng()*1.4)
    }
    p.fillStyle='#8f8b84'
    for(let i=0;i<4;i++){p.fillRect(i*64,0,1,h);p.fillRect(0,i*64,w,1)}
  },
  // Bricks of 3:1. The bond closes after six units each way.
  herringbone(p,w,h){
    const rng=random(25115),n=12,u=w/n
    p.fillStyle='#77726c';p.fillRect(0,0,w,h)
    for(let y=-6;y<n+3;y++)for(let k=-2;k<3;k++){
      const x=y+6*k
      for(const [i,j,l,m] of [[x,y,3,1],[x-1,y,1,3]]){
        const v=Math.round(211+31*rng())
        p.fillStyle=`rgb(${v},${v-3},${v-7})`
        p.fillRect(i*u+1,j*u+1,l*u-2,m*u-2)
      }
    }
  },
  // Cream strips cross between fields of three by three brown tiles.
  lattice(p,w,h){
    const rng=random(233),half=w/2
    p.fillStyle='#cdc5b4';p.fillRect(0,0,w,h)
    for(let x=0;x<2;x++)for(let y=0;y<2;y++)for(let i=0;i<3;i++)for(let j=0;j<3;j++){
      const v=Math.round(100+17*rng())
      p.fillStyle=`rgb(${v+6},${v},${v-3})`
      p.fillRect(x*half+34+i*31,y*half+34+j*31,30,30)
    }
    p.fillStyle='#8f887c'
    for(const x of [0,half]){
      p.fillRect(x,0,1,h);p.fillRect(x+32,0,1,h);p.fillRect(0,x,w,1);p.fillRect(0,x+32,w,1)
    }
  },
  // Grey granite with narrow black slabs in a staggered sequence.
  slabs(p,w,h){
    const rng=random(231)
    for(let i=0;i<8;i++)for(let j=0;j<4;j++){
      const v=Math.round(205+34*rng()),shift=i%2?32:0
      p.fillStyle=`rgb(${v},${v+1},${v})`
      for(const wrap of [0,-w])p.fillRect(j*64+shift+wrap,i*32,64,32)
      if(i%2||(i/2+j)%2)continue
      p.fillStyle='#4c5054';p.fillRect(j*64,i*32,64,16)
    }
    for(let i=0;i<4200;i++){
      p.fillStyle=rng()>.5?'#6b6d6d55':'#ffffff48';p.fillRect(rng()*w,rng()*h,1.4,1.4)
    }
    p.fillStyle='#7d807f'
    for(let i=0;i<8;i++){
      p.fillRect(0,i*32,w,1)
      for(let j=0;j<4;j++)p.fillRect(j*64+(i%2?32:0),i*32,1,32)
    }
  }
}
// Quarry tiles 0.24 m square between wide dark joints.
paints.quarry=(p,w,h)=>{
  const rng=random(242)
  p.fillStyle='#5f5a54';p.fillRect(0,0,w,h)
  for(let i=0;i<4;i++)for(let j=0;j<4;j++){
    const v=Math.round(214+30*rng())
    p.fillStyle=`rgb(${v},${v-2},${v-5})`;p.fillRect(i*64+1.5,j*64+1.5,61,61)
  }
}
// Clay pavers 0.3 by 0.1 m in running bond, long side along the platform.
paints.pavers=(p,w,h)=>{
  const rng=random(222)
  p.fillStyle='#4d4b48';p.fillRect(0,0,w,h)
  for(let i=0;i<6;i++)for(let j=-1;j<2;j++){
    const v=Math.round(208+34*((i*5+(j+2)%2*3)%7)/7+8*rng())
    p.fillStyle=`rgb(${v},${v-1},${v-4})`
    p.fillRect(i*w/6+1.5,j*128+(i%2?64:0)+1.5,w/6-3,125)
  }
}
// Unglazed 0.15 m squares with open joints.
paints.small=(p,w,h)=>{
  const rng=random(202)
  p.fillStyle='#807b74';p.fillRect(0,0,w,h)
  for(let i=0;i<8;i++)for(let j=0;j<8;j++){
    const v=Math.round(218+28*rng())
    p.fillStyle=`rgb(${v},${v-2},${v-5})`;p.fillRect(i*32+1,j*32+1,30,30)
  }
}
// The same squares at 0.3 m, on Line 5.
paints.square=paints.small
// Octagons of 0.2 m around small set-in squares.
paints.octagon=(p,w,h)=>{
  const rng=random(243),n=4,u=w/n,c=u*.29
  p.fillStyle='#7f7870';p.fillRect(0,0,w,h)
  for(let i=0;i<n;i++)for(let j=0;j<n;j++){
    const x=i*u+1.5,y=j*u+1.5,q=u-3,v=Math.round(214+24*rng())
    p.fillStyle=`rgb(${v},${v-3},${v-8})`
    p.beginPath();p.moveTo(x+c,y);p.lineTo(x+q-c,y);p.lineTo(x+q,y+c);p.lineTo(x+q,y+q-c)
    p.lineTo(x+q-c,y+q);p.lineTo(x+c,y+q);p.lineTo(x,y+q-c);p.lineTo(x,y+c);p.fill()
  }
  p.fillStyle='#bdb5aa'
  for(let i=0;i<=n;i++)for(let j=0;j<=n;j++){
    const r=c-2.5
    p.beginPath();p.moveTo(i*u-r,j*u);p.lineTo(i*u,j*u-r);p.lineTo(i*u+r,j*u);p.lineTo(i*u,j*u+r);p.fill()
  }
}
// Woven bars of brown and buff 0.1 m tiles, six by two.
paints.steps=(p,w,h)=>{
  const rng=random(236),n=16,u=w/n
  p.fillStyle='#4a423c';p.fillRect(0,0,w,h)
  for(let i=0;i<n;i++)for(let j=0;j<n;j++){
    const across=((i>>2)+(j>>2))%2===0,dark=across?(j>>1)%2===0:(i>>1)%2===0
    const v=Math.round((dark?112:206)+18*rng())
    p.fillStyle=`rgb(${v+5},${v-4},${v-14})`;p.fillRect(i*u+.7,j*u+.7,u-1.4,u-1.4)
  }
}
// Metal ceiling panels, 0.6 by 1.2 m.
paints.panels=(p,w,h)=>{
  p.fillStyle='#f6f5f1';p.fillRect(0,0,w,h)
  p.fillStyle='#a9a8a3'
  for(let i=0;i<4;i++)p.fillRect(i*w/4,0,2,h)
  for(let i=0;i<2;i++)p.fillRect(0,i*h/2,w,2)
}
// Diagonal bands that close around a pier.
paints.hazard=(p,w,h)=>{
  p.fillStyle='#d8a92c';p.fillRect(0,0,w,h)
  p.fillStyle='#23262a'
  for(let i=-2;i<8;i++){
    const x=i*w/4
    p.beginPath();p.moveTo(x,h);p.lineTo(x+w/8,h);p.lineTo(x+w/8+w/4,0);p.lineTo(x+w/4,0);p.fill()
  }
}
// Corrugated translucent sheet of the roof lights.
paints.sheeting=(p,w,h)=>{
  const rng=random(777)
  for(let i=0;i<16;i++){
    const v=Math.round(238+14*rng()),ramp=p.createLinearGradient(0,i*16,0,i*16+16)
    ramp.addColorStop(0,`rgb(${v},${v},${v-9})`);ramp.addColorStop(.62,`rgb(${v-14},${v-15},${v-28})`)
    ramp.addColorStop(.8,`rgb(${v-64},${v-68},${v-82})`);ramp.addColorStop(1,`rgb(${v},${v},${v-9})`)
    p.fillStyle=ramp;p.fillRect(0,i*16,w,16)
  }
  p.fillStyle='#8f8c80';p.fillRect(0,0,3,h)
}
// Metres covered by one repeat of each canvas.
export const repeats:Record<string,number>={brick:.96,upright:.88,terrazzo:1.6,small:1.2,square:2.4,quarry:.96,pavers:.6,octagon:.8,steps:1.6,herringbone:.9,lattice:.92,slabs:2.4,sheeting:1.7,panels:2.4}
export function finish(kit:Surfaces,kind:string){
  const key='line2-'+kind
  if(!kit.has(key)){
    const map=kit.keep(canvasMap(256,256,paints[kind]))
    map.wrapS=map.wrapT=T.RepeatWrapping
    if(kind==='sheeting'){
      kit.set(key,new T.MeshStandardMaterial({map,roughness:.5,transparent:true,opacity:.78,depthWrite:false}))
      return key
    }
    if(kind==='panels'){
      // Stands in for the light that the pale floor throws back up.
      kit.set(key,new T.MeshStandardMaterial({map,emissive:0xffffff,emissiveMap:map,emissiveIntensity:.22,roughness:.7}))
      return key
    }
    const wall=kind==='brick'||kind==='upright'
    kit.set(key,new T.MeshStandardMaterial({map,bumpMap:map,bumpScale:wall?.012:.004,roughness:wall?.3:.42}))
  }
  return key
}
