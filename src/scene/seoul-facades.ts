import * as T from 'three'
import {Batch,random,tint} from './geometry.ts'
import type {Course} from '../course.ts'
import type {SeoulLand} from './seoul-land.ts'
import type {Clearance} from './clearance.ts'
import {canvasMap,type LightMode,type Surfaces} from './materials.ts'

// The first six numbers retain the common footprint format. The remaining
// fields are OSM building use, above-ground storeys, 동 number and offsets.
export type SeoulBlock=[x:number,z:number,w:number,l:number,yaw:number,h:number,kind?:number,floors?:number,number?:number,outline?:number[]]
const balcony=0,stairs=1,glass=2,brick=3,shops=4,storage=5,end=6,labels=7
export const mirrorLayer=6
// Use the existing transparent tree atlas for the planted courtyards.
const trees=[0,1,2,3].map(n=>{
  const g=new T.PlaneGeometry(1,1)
  const uv=g.attributes.uv
  const split=n<2?.51:.552,left=n%2?split:0,right=n%2?1:split
  for(let i=0;i<uv.count;i++)uv.setXY(i,left+(right-left)*uv.getX(i),n<2?.48+uv.getY(i)*.52:uv.getY(i)*.478)
  return g
})
export async function loadSeoulTrees(kit:Surfaces){
  const texture=kit.keep(await new T.TextureLoader().loadAsync('/art/riverside-trees.png'))
  texture.colorSpace=T.SRGBColorSpace;texture.anisotropy=4
  kit.set('apartment trees',new T.MeshStandardMaterial({map:texture,alphaTest:.42,roughness:1}))
}

// Two matching sheets. Curtains, blinds, lighting and mullions are painted
// together so light can never spill across a parapet. Modules are four bays
// wide and eight storeys tall. Ichon-ro reference (apartment access side)
// https://map.kakao.com/link/roadview/37.524373,126.956611
function sheets(kit:Surfaces){
  const rng=random(17186)
  let wall!:CanvasRenderingContext2D
  const albedo=kit.keep(canvasMap(2048,1024,c=>{wall=c}))
  const emission=kit.keep(canvasMap(2048,1024,light=>{
    light.fillStyle='black';light.fillRect(0,0,2048,1024)
    for(let style=0;style<=end;style++){
      for(let row=0;row<8;row++)for(let col=0;col<4;col++){
        const x=(style%4)*512+col*128,y=style<4?512+row*64:row*64
        const fill=(a:number,b:number,w:number,h:number,color:string)=>{
          wall.fillStyle=color;wall.fillRect(x+a,y+b,w,h)
        }
        const pane=(a:number,b:number,w:number,h:number,n:number)=>{
          const office=style===glass||style===shops
          const lit=rng()<(office?.29:style===stairs?.32:.38)
          const color=(office?['#fcc687','#ddf3ff','#f1faff','#c8eafe']:['#f8be7e','#eefcff','#ffdb9c','#ffd89c','#f0ddc0'])[Math.floor(rng()*(office?4:5))]
          const blinds=rng()<.48?Math.floor(rng()*h*.95):0
          fill(a-1,b-2,w+2,h+4,'#73767a')
          fill(a,b-1,w,h+2,office?'#324550':'#dee1df')
          for(let j=0;j<n;j++){
            const left=x+a+j*w/n+1,top=y+b+1,s=w/n-2,t=h-2
            const window=wall.createLinearGradient(left,top,left,top+t)
            window.addColorStop(0,office?'#3c5869':'#485459')
            window.addColorStop(.23,office?'#7594a0':'#8297a0')
            window.addColorStop(1,office?'#385769':'#506269')
            wall.fillStyle=window;wall.fillRect(left,top,s,t)
            wall.fillStyle=rng()>.5?'#14253642':'#d8e9ff2a'
            wall.fillRect(left,top,s,t)
            wall.fillStyle=rng()<.72?'#eadfcfc2':'#b6c3cbd0'
            wall.fillRect(left,top,s,blinds)
            if(lit){
              const glow=light.createLinearGradient(left,top,left,top+t)
              glow.addColorStop(0,color);glow.addColorStop(1,color+'65')
              light.globalAlpha=.19+rng()*.71;light.fillStyle=glow
              light.fillRect(left,top,s,t)
              light.globalAlpha=1;light.fillStyle='#000b';light.fillRect(left,top,s,blinds)
              if(office&&blinds<6){light.fillStyle='#e5f7ff';light.fillRect(left+2,top+6,s-4,2)}
              if(rng()<.53){light.fillStyle='#110b049a';light.fillRect(left,top+t*.67,s*.63,t*.33)}
            }
          }
        }
        fill(0,0,128,64,['#ebebe5','#e7e6df','#4a646f','#b58874','#bcc1bf','#c2c8c7','#eaedea'][style])
        fill(0,0,128,3,'#2d323835');fill(0,3,128,4,'#24253010')
        switch(style){
          case balcony:
            pane(2,6,70,46,3);pane(74,6,52,46,3)
            for(let i=0;i<20;i++)fill(2+i*6.3,37,1,17,'#a3acad')
            fill(0,36,128,2,'#c1c9ce');fill(0,53,128,3,'#535f62')
            break
          case stairs:
            pane(3,9,33,25,2);pane(46,9,27,25,2)
            fill(82,0,38,64,'#919ea1');fill(84,0,35,64,'#b7c8cd')
            pane(87,4,29,49,2);fill(119,0,5,64,'#3a3b3c3d')
            fill(5,41,19,14,'#c3c8ca');fill(7,43,10,10,'#727c80')
            break
          case glass:
            pane(0,3,64,45,3);pane(64,3,64,45,3)
            fill(0,52,128,2,'#adbac2');fill(0,62,128,2,'#273843')
            break
          case brick:
            for(let j=0;j<16;j++)for(let i=0;i<9;i++)
              fill(16*i,j*4,15,3,rng()<.4?'#29101138':'#ffc89e40')
            pane(10,11,44,30,3);pane(70,11,44,30,3)
            fill(0,58,128,4,'#c6c3be')
            break
          case shops:
            pane(3,7,122,44,6);fill(0,57,128,4,'#545b5a')
            break
          case storage:
            for(let i=0;i<21;i++)fill(6*i,0,2,64,'#5353532a')
            pane(7,6,114,15,8);break
          case end:
            fill(0,0,128,1,'#9ea4a4')
            fill(0,1,128,1,'#f4f4ef');break
        }
      }
    }
    wall.fillStyle='#eaedea';wall.fillRect(1536,0,512,512)
    wall.font='bold 104px sans-serif';wall.textAlign='center';wall.fillStyle='#384650'
    for(let i=0;i<10;i++)wall.fillText(String(i),1600+(i%4)*128,100+Math.floor(i/4)*128)
  }))
  return {albedo,emission}
}

const textures=new WeakMap<Surfaces,ReturnType<typeof sheets>>()
export function seoulFacade(kit:Surfaces,mode:LightMode){
  const id='Seoul buildings '+mode
  if(kit.has(id))return id
  let tex=textures.get(kit)
  if(!tex){tex=sheets(kit);textures.set(kit,tex)}
  const mat=new T.MeshStandardMaterial({map:tex.albedo,vertexColors:true,roughness:.74,
    emissiveMap:tex.emission,emissive:0xffffff,emissiveIntensity:mode==='day'?0:mode==='dusk'?.67:1.72})
  mat.customProgramCacheKey=()=> 'seoul-blocks-v1'
  mat.onBeforeCompile=shader=>{
    shader.vertexShader='attribute float sheet; varying vec2 region;\n'+shader.vertexShader.replace('#include <uv_vertex>',`
      #include <uv_vertex>
      region=vec2(mod(sheet,4.),floor(sheet*.25));
    `)
    shader.fragmentShader='varying vec2 region;\n'+shader.fragmentShader
      .replace('#include <map_fragment>',`
        vec2 scale=vec2(.25,.5);
        // Randomly permute source bays in each module. The integer
        // offset changes at a bay edge, so glazing stays on the mullions.
        vec2 grid=vec2(4.,8.);
        vec2 cell=floor(vMapUv*grid);
        vec2 seed=fract(cell*vec2(.17379,.6491));
        seed+=dot(seed,seed.yx+13.851);
        vec2 variation=fract(seed.xy*seed.yx+seed);
        vec2 uv=vMapUv;
        if(region.y<.5||region.x<1.5)uv+=floor(variation*grid)/grid;
        vec2 offset=(region+fract(uv))*scale;
        vec2 dx=dFdx(vMapUv)*scale,dy=dFdy(vMapUv)*scale;
        diffuseColor*=textureGrad(map,offset,dx,dy);
      `)
      .replace('#include <emissivemap_fragment>',`
        totalEmissiveRadiance*=textureGrad(emissiveMap,offset,dx,dy).rgb*(.36+variation.x);
        totalEmissiveRadiance*=mix(vec3(.75,.92,1.11),vec3(1.1,.95,.85),variation.y);
      `)
  }
  return kit.set(id,mat)
}

// Suppress simplified OSM boxes overlapping the full Yongsan station model.
function stationFootprint(c:Course){
  const station=c.stations.find(s=>s.stop.name==='용산')
  if(!station)return
  const p=c.frame(station.d)
  const offset=(c.line.code.startsWith('Kc')?49:17)*c.dir
  const cx=p.x-p.dz*offset,cz=p.z+p.dx*offset
  return (x:number,z:number,w:number,l:number,yaw:number)=>{
    const dx=x-cx,dz=z-cz
    if(Math.abs(dx)>300||Math.abs(dz)>300)return false
    const cs=Math.cos(yaw),sn=Math.sin(yaw)
    const a=Math.abs(p.dz*cs-p.dx*sn),b=Math.abs(p.dx*cs+p.dz*sn)
    return Math.abs(dx*p.dz-dz*p.dx)<110+(w*a+l*b)/2&&Math.abs(dx*p.dx+dz*p.dz)<123+(w*b+l*a)/2&&
      Math.abs(dx*cs+dz*sn)<w/2+110*a+123*b&&Math.abs(dx*sn-dz*cs)<l/2+110*b+123*a
  }
}

// Draw a complete tile in one indexed mesh. No extra draw call per apartment,
// projected stair core, window or 동 number. All points are in map metres.
export class SeoulBlocks extends Batch{
  private station=stationFootprint(this.course)
  private p:number[]=[]
  private uv:number[]=[]
  private colors:number[]=[]
  private sheet:number[]=[]
  private idx:number[]=[]
  private geometry?:T.BufferGeometry
  private material=''
  private point(x:number,z:number,y:number,u:number,v:number,type:number,c:T.Color,f:number){
    this.p.push(x,y,z);this.uv.push(u,v);this.sheet.push(type)
    this.colors.push(c.r*f,c.g*f,c.b*f)
  }
  building(row:SeoulBlock,ground:number,mode:LightMode,near:boolean){
    const [x,z,w,l,yaw,known,use,levels,number,ring]=row
    const angle=yaw*.001
    if(this.station?.(x,z,w,l,angle)||x===-3337&&z===5122)return
    this.material=seoulFacade(this.kit,mode)
    if(x===-1868&&z===4557)return this.saenamteo(ground,mode)
    const rng=random(Math.imul(x,7819)^Math.imul(z,46187))
    const area=w*l
    const h=known||Math.round(use===3?8+rng()*4:Math.min(38,4+rng()*Math.sqrt(area)*.54))
    const apt=use===1||!use&&h>28&&Math.max(w,l)>2*Math.min(w,l)
    const office=!apt&&(use===2||h>=27)
    const floors=levels||Math.max(1,Math.round(h/(office?4:3)))
    const top=ground+h
    const c=Math.cos(angle),s=Math.sin(angle)
    const outline:T.Vector2[]=[]
    if(ring){
      for(let i=0;i<ring.length;i+=2)outline.push(new T.Vector2(x+ring[i],z+ring[i+1]))
    }else{
      for(const [a,b] of [[-1,-1],[1,-1],[1,1],[-1,1]])
        outline.push(new T.Vector2(x+(c*a*w-s*b*l)*.5,z+(s*a*w+c*b*l)*.5))
    }
    if(!T.ShapeUtils.isClockWise(outline))outline.reverse()
    const color=new T.Color((apt?[0xf5f5ef,0xfff7e9,0xe4edef,0xf3e7d5]:office?[0xe7edf5,0xd2e8ea,0xb9cece,0xdfddd1]:
      [0xe0d9ce,0xe7d2bd,0xe4e7eb,0xdadbdc])[Math.floor(rng()*4)])
    const roof=new T.Color(office?0x959797:0x80908c)
    for(let i=0;i<outline.length;i++){
      const a=outline[i],b=outline[(i+1)%outline.length]
      const length=a.distanceTo(b),dx=(b.x-a.x)/length,dz=(b.y-a.y)/length
      const side=apt&&length<Math.min(16,Math.max(w,l)*.55)
      const style=side?end:apt?(dx>0?balcony:stairs):use===3?storage:office?glass:h<14&&area<300?brick:shops
      const units=Math.max(1,Math.round(length/(style===stairs?8:style===glass?7.4:6.2)))
      const u=Math.floor(rng()*4)*.25,v=Math.floor(rng()*8)*.125
      const wall=(ax:number,az:number,bx:number,bz:number,y:number,high:number,style:number,
        left:number,right:number,low:number,up:number,shade:T.Color,bottom:number)=>{
        const k=this.p.length/3
        this.point(ax,az,y,left,low,style,shade,bottom);this.point(bx,bz,y,right,low,style,shade,bottom)
        this.point(ax,az,high,left,up,style,shade,1);this.point(bx,bz,high,right,up,style,shade,1)
        this.idx.push(k,k+1,k+2,k+1,k+3,k+2)
      }
      wall(a.x,a.y,b.x,b.y,ground,top,style,u,u+units*.25,v,v+floors*.125,color,.64)
      wall(a.x,a.y,b.x,b.y,ground-7,ground,end,0,.125,0,.125,roof,.65)
      if(near&&side&&number&&length>7&&h>19){
        const digits=String(number),size=Math.min(2.45,length/(digits.length+1))
        const lo=top-h*.24
        for(let digit=0;digit<digits.length;digit++){
          const offset=length/2+(digit-digits.length/2)*size
          const ax=a.x+offset*dx-.055*dz,az=a.y+offset*dz+.055*dx
          const n=Number(digits[digit]),left=n%4*.25,up=1-Math.floor(n/4)*.25
          wall(ax,az,ax+dx*size,az+dz*size,lo,lo+size*1.34,labels,left+.01,left+.24,up-.24,up-.01,color,1)
        }
      }
      if(near&&side&&length>9&&h>20){
        const yaw=-Math.atan2(dz,dx)
        this.block('base',a.x+dx*.9-dz*.16,ground+h*.5,a.y+dz*.9+dx*.16,1.8,h+.3,.48,0x9ba9b1,yaw)
        for(let j=1;j<floors;j++)this.block('paint',a.x+dx*.88-dz*.43,ground+(j+.48)*h/floors,a.y+dz*.88+dx*.43,.68,.93,.08,0x293c4b,yaw)
      }
      if(near&&apt&&length>13&&h>18){
        const n=Math.max(1,Math.round(length/19))
        const yaw=-Math.atan2(dz,dx)
        for(let j=0;j<n;j++){
          const mid=(j+.5)*length/n
          const mx=a.x+dx*mid,mz=a.y+dz*mid
          if(style===stairs){
            this.block('base',mx-dz*.61,ground+h*.5,mz+dx*.61,2.45,h+1.1,1.42,color,yaw)
            this.block('base',mx+dz*.7,top+1.34,mz-dx*.7,4.3,3.5,5.1,0xafb4ae,yaw)
            this.block('base',mx+dz*.7,top+3.13,mz-dx*.7,4.6,.27,5.5,0x5c6b6c,yaw)
          }else{
            this.block('base',mx-dz*.26,ground+h*.5,mz+dx*.26,.66,h+.38,.8,color,yaw)
          }
        }
      }
      if(near&&length>6){
        this.block('base',(a.x+b.x)/2,top+.14,(a.y+b.y)/2,length+.21,.36,.44,color,-Math.atan2(dz,dx))
      }
    }
    if(near||h<20){
      const k=this.p.length/3
      for(const point of outline)this.point(point.x,point.y,top,.03,.03,end,roof,1)
      if(!ring)this.idx.push(k,k+1,k+2,k,k+2,k+3)
      else for(const face of T.ShapeUtils.triangulateShape(outline,[]))this.idx.push(k+face[0],k+face[1],k+face[2])
    }
    if(near&&!ring&&w>7&&l>6){
      this.block('base',x,top+1.2,z,Math.min(6,w*.34),2.65,Math.min(6,l*.45),0xa4a29c,-angle)
      for(let i=0;i<Math.min(3,w/8);i++){
        const offset=i*1.58-w*.23
        this.block('base',x+c*offset-s*l*.31,top+.58,z+s*offset+c*l*.31,1.36,1.18,.75,0xd4d5ce,-angle)
      }
    }
    if(h>65){
      this.block('red',outline[0].x,top+.53,outline[0].y,.68,.58,.68,0xff6561)
    }
    // Parc.1's paired red corner columns carry the visible crown above
    // the office floors, unlike the neighbouring silver IFC towers.
    if(x===-4487&&z===4366||x===-4432&&z===4323){
      for(const a of outline)this.block('paint',a.x,ground+h*.5+3,a.y,2.5,h+6,2.5,0xb23630,-angle)
    }
  }
  // Saenamteo Memorial Catholic Church. Five rising hip roofs, with the
  // corners lifted more sharply than the centres of the tiled eaves.
  // https://muakjae.com/44/?bmode=view&idx=162654460
  private saenamteo(base:number,mode:LightMode){
    const angle=-.7746,c=Math.cos(angle),s=Math.sin(angle)
    const point=(x:number,z:number,y:number)=>new T.Vector3(-1868+c*x-s*z,base+y,4557+s*x+c*z)
    const box=(x:number,z:number,y:number,w:number,l:number,h:number,col:number,key='base')=>{
      const p=point(x,z,y)
      this.block(key,p.x,p.y,p.z,w,h,l,col,-angle)
    }
    const stone=0xe4cca7,trim=0xece0cb,tile=new T.Color(0x374145)
    box(0,0,.6,46,29,7.4,0x837e79)
    for(const [i,[w,l,y]] of [[47,32,9],[41,27,15],[14.8,13,22],[12.5,11,26],[10,9,30]].entries()){
      const height=i<3?6:4,mid=y-height*.5
      box(0,0,mid,w-5,l-5,height,stone)
      for(const sign of [-1,1]){
        box(0,sign*(l-4.9)/2,mid,w-6,.08,height*.38,mode==='day'?0x343237:0x8b7358,mode==='day'?'base':'light')
        box(sign*(w-4.9)/2,0,mid,.08,l-6,height*.38,0x343237)
        const bays=i<2?8:3
        for(let j=0;j<=bays;j++)box((j/bays-.5)*(w-6),sign*(l-4.8)/2,mid,.46,.76,height,trim)
      }
      box(0,0,y-.34,w-2,l-2,.36,trim)
      box(0,0,y+1.38,w-8.4,l-7.6,2.98,0x3f4954)
      for(let face=0;face<4;face++){
        const count=i<2?24:12
        const first=this.p.length/3
        let last:T.Vector3|undefined
        for(let n=0;n<=count;n++){
          const t=2*n/count-1,corner=t**4
          for(let j=0;j<=4;j++){
            const depth=j/4
            const a=(face===0||face===3?1:-1)*(face%2? t:1)
            const b=(face<2?1:-1)*(face%2?1:-t)
            const p=point(a*(w*.5-4.25*depth),b*(l*.5-3.85*depth),y+3*depth**1.6+corner*(1.1-depth*.7))
            const k=this.p.length/3
            this.point(p.x,p.z,p.y,.1,.1,end,tile,n%2?.82:1.12)
            if(k>=first+5&&j>0)this.idx.push(k-6,k-5,k,k-6,k,k-1)
            if(!j){
              if(last)this.rod('base',last,p,.14,trim,.25)
              last=p
            }
          }
        }
      }
    }
    box(0,0,32.86,2,2,.37,0x494841)
    box(0,0,34.6,.26,.28,3.3,0xa79873)
    box(0,0,35,2.2,.28,.22,0xa79873)
  }
  // The bronze curtain wall of 63 Square flares out at the lower floors.
  // Footprint centre/orientation and the overall height come from the OSM
  // way. The taper and crowns are approximations based on river views.
  tower63(base:number,mode:LightMode){
    this.material=seoulFacade(this.kit,mode)
    const color=new T.Color(0xffb75e)
    const c=Math.cos(.67),s=Math.sin(.67),x=-3337,z=5122
    for(let i=0;i<60;i++){
      const depth=28+15*Math.exp(-i*.14)
      const next=28+15*Math.exp(-(i+1)*.14)
      const y=base+i*4.1
      for(let side=0;side<4;side++){
        const k=this.p.length/3
        for(let j=0;j<4;j++){
          const a=(side+j%2)%4
          const dx=a<2?31:-31,dz=(a===0||a===3?1:-1)*(j<2?depth:next)/2
          const u=j%2*(side%2===0?1:2.25),v=(i+Math.floor(j/2))*.125
          this.point(x+dx*c+dz*s,z-dx*s+dz*c,j<2?y:y+4.1,u,v,glass,color,side%2?1.8:1.1)
        }
        this.idx.push(k,k+1,k+2,k+1,k+3,k+2)
      }
      this.block('paint',x,y,z,62.28,.34,depth+.2,0x80552a,.67)
    }
    this.block('steel',x,base+248,z,60,4,27,0x875728,.67)
    this.block(mode==='day'?'paint':'light',x,base+250,z,61,.7,28,0xf9a148,.67)
    this.block('steel',x,base+251,z,38,2,21,0x594231,.67)
    for(const end of [-1,1])this.block('red',x+end*16*c,base+252,z-end*16*s,.92,.9,.92)
  }
  private tree(x:number,z:number,y:number,height:number,rng:()=>number){
    const shape=trees[Math.floor(rng()*trees.length)]
    const angle=rng()*Math.PI,shade=tint(0xe6ead7,.6+rng()*.49)
    for(let i=0;i<2;i++){
      const matrix=new T.Matrix4().makeRotationY(angle+i*1.52)
      matrix.scale(new T.Vector3(height*(.79+rng()*.35),height,1))
      matrix.setPosition(x,y+.47*height,z)
      this.add(shape,'apartment trees',matrix,shade)
    }
  }
  courtyard(row:SeoulBlock,land:SeoulLand,clearance:Clearance){
    const [x,z,width,length,yaw,height,kind]=row
    if(kind!==1||height<25||width<30)return
    const rng=random(x*12787+z*1283)
    const a=yaw*.001,c=Math.cos(a),s=Math.sin(a)
    const offset=(length*.5+3.6)*(c>0?1:-1)
    for(let i=5;i<width;i+=9+rng()*6){
      const tx=x+c*(i-width*.5)-s*offset,tz=z+s*(i-width*.5)+c*offset
      const y=land.ground(tx,tz)
      if(clearance.floor(tx,tz,8,8,a)>y||land.onTrack(tx,tz,8,8,a))continue
      this.tree(tx,tz,y,5+rng()*4,rng)
    }
  }
  // Ichon-ro runs immediately west of the tracks, screened by posts,
  // steel lower panels and a row of trees behind the wall.
  // https://map.kakao.com/link/roadview/37.524566,126.957342
  ichon(land:SeoulLand,clearance:Clearance){
    const rng=random(582)
    const row=(x:number,z:number,u:number,v:number,barrier=false)=>{
      const length=Math.hypot(u-x,v-z),dx=(u-x)/length,dz=(v-z)/length
      const count=Math.ceil(length/3.5),step=length/count,angle=Math.atan2(dz,dx)
      for(let i=0;i<count;i++){
        const mx=x+step*dx*(i+.5),mz=z+step*dz*(i+.5)
        const base=land.ground(mx,mz)
        if(clearance.floor(mx,mz,step,5,angle)>base||land.onTrack(mx,mz,step,5,angle))continue
        if(barrier){
          this.block('cement',mx,base+1.5,mz,step+.04,6.2,.74,0x929187,-angle)
          this.block('base',mx,base+5.8,mz,step,2.5,.22,0xc9cdcd,-angle)
          for(const level of [4.7,5.1,6.99])this.block('paint',mx,base+level,mz,step,.24,.24,level>6?0x61898e:0x834345,-angle)
          this.block('steel',mx-.5*step*dx,base+5.79,mz-.5*step*dz,.15,2.68,.37,0x52616a,-angle)
        }
        if(i%2)continue
        const tx=mx+(barrier?-dz*2.2:0),tz=mz+(barrier?dx*2.2:0)
        this.tree(tx,tz,base,7.8+rng()*4.6,rng)
      }
    }
    row(-1813,4561,-1896,4649,true)
    row(-1705,4589,-1766,4629)
    row(-1805,4676,-1851,4714)
    row(-1948,4664,-1995,4615)
    row(-1902,4640,-1817,4558)
    row(-1967,4581,-1902,4648)
    row(-1938,4502,-1873,4565)
    row(-1875,4598,-1954,4517)
    // Angled parking courts between the Daelim blocks and Ichon-ro.
    for(let i=0;i<38;i++){
      const x=-2009+i*1.95,z=4528+i*1.93,y=land.ground(x,z)
      const angle=.781
      this.block('base',x,y-.62,z,2.79,1.7,12.8,0x57585a,-angle)
      for(const sign of [-1,1]){
        const a=x-sign*2.76,b=z+sign*2.76
        if(i%8===0){
          this.block('steel',a,y+3.5,b,.12,6.9,.12,0x808485)
          this.block('lamp',a,y+7,b,.35,.15,.9,0xffce8d,-angle)
          continue
        }
        if(rng()>.7)continue
        const col=[0xd6d6d1,0x334457,0x99968e,0x343537,0xc9cbcb][Math.floor(rng()*5)]
        this.block('paint',a,y+1.08,b,1.81,.86,4.64,col,-angle)
        this.block('steel',a,y+1.67,b,1.67,.58,2.96,0x303641,-angle)
        this.block('base',a,y+1.98,b,1.58,.12,2.68,col,-angle)
      }
    }
  }
  override finish(){
    if(this.p.length){
      const g=this.geometry=new T.BufferGeometry()
      g.setAttribute('position',new T.Float32BufferAttribute(this.p,3))
      g.setAttribute('color',new T.Float32BufferAttribute(this.colors,3))
      g.setAttribute('uv',new T.Float32BufferAttribute(this.uv,2))
      g.setAttribute('sheet',new T.Float32BufferAttribute(this.sheet,1))
      g.setIndex(this.idx);g.computeVertexNormals();g.computeBoundingSphere()
      const mesh=new T.Mesh(g,this.kit.material(this.material))
      mesh.castShadow=mesh.receiveShadow=true
      this.group.add(mesh)
      this.p=[];this.colors=[];this.uv=[];this.sheet=[];this.idx=[]
    }
    super.finish()
    this.group.traverse(o=>o.layers.enable(mirrorLayer))
    return this
  }
  override dispose(){this.geometry?.dispose();super.dispose()}
}
