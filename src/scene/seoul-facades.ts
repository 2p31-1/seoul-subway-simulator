import {gyeonginHallRow} from './stations/gyeongin-halls.ts'
import {dangsanWalk} from './dangsan-walk.ts'
import * as T from 'three'
import {Batch,random,tint} from './geometry.ts'
import {onStreet} from './street-finish.ts'
import {Storefronts,storefrontSite} from './storefronts.ts'
import {namedBuilding} from './stations/town.ts'
import {shopsAt} from './shop-map.ts'
import {Shopfronts,shopLayout} from './shopfronts.ts'
import {dragonCity,estates,hotelTrim,ichonEstate,officeCrown,pavement,ridgeRoof,ruralRoof,skylineFog,towerType,yeoncheonForm} from './seoul-landmarks.ts'
import type {Course} from '../course.ts'
import type {SeoulLand} from './seoul-land.ts'
import type {Clearance} from './clearance.ts'
import {canvasMap,type LightMode,type Surfaces} from './materials.ts'

// The first six numbers retain the common footprint format. The remaining
// fields are OSM building use, above-ground storeys, 동 number and offsets.
export type SeoulBlock=[x:number,z:number,w:number,l:number,yaw:number,h:number,kind?:number,floors?:number,number?:number,outline?:number[]]
// Seoul Institute, Seoul Landscape Archive, Jan 2015. Compare the two
// directions along the roof, https://data.si.re.kr/photo/05T00203Db3000
// and https://data.si.re.kr/photo/05T00204Db6000 . Resize only the three
// approximate infill lots on the east side. Dimensions and storeys inferred
// from the views, preserving the anchors, road clipping and roof queries.
export function dangsanInfill(row:SeoulBlock):SeoulBlock{
  const [x,z]=row
  if(x===-6613&&z===3458)return [x,z,19,15,561,33,2,8]
  if(x===-6626&&z===3471)return [x,z,19,15,561,16,0,4]
  if(x===-6643&&z===3492)return [x,z,15,17,561,15,0,4]
  return row
}
function stationFront(x:number,z:number){
  if(x===-6591&&z===3414||x===-6613&&z===3458)return 'piers'
  if(x===-6724&&z===3486||x===-6697&&z===3450||x===-6682&&z===3408)return 'ribbon'
  if(x===-6626&&z===3471||x===-6643&&z===3492)return 'shops'
  // Dong Seoul terminal, https://data.si.re.kr/photo/05F00105Dc6000
  if(x===10276&&z===3484)return 'terminal'
}
// Green waterproofing, blue sheet-metal and red brick by station district.
// Seoul Institute landscape views, https://data.si.re.kr/photo/<code>.
// Palette samples describe the neighbourhood, not individual roof surveys.
function roofDistrict(x:number,z:number){
  if(x<0)return Math.abs(x+5540)<400&&Math.abs(z-8650)<230?'sindaebang':undefined // 06L03002Dc60000
  if(Math.abs(x-6904)<250&&Math.abs(z-2379)<160)return 'seongsu' // 05P02105Dc4000, 05P02106Dc7000
  if(Math.abs(x-8063)<250&&Math.abs(z-2839)<150)return 'konkuk' // 07F00302Dc52000생활
  if(Math.abs(x-9563)<260&&Math.abs(z-3202)<180)return 'guui' // 06F00903Dc82000
  if(Math.abs(x-7553)<320&&Math.abs(z+10029)<230)return 'nowon' // 07I00501Dc42000생활
  if(Math.abs(x-6165)<150&&Math.abs(z+9678)<290)return 'changdong' // 07J02301Dc72000구조
}
// Two large OSM outlines cover both the low podium and a much narrower
// tower. Retain their full heights over the tower only. Insets in local
// metres are estimates from 07F03001Db10000생활 and 07J02301Dc72000구조.
function stationTower(x:number,z:number){
  if(x===10410&&z===3366)return {u:-30,v:-40,w:72,l:26,base:48,levels:10,techno:true}
  if(x===6342&&z===-9826)return {u:-36,v:0,w:44,l:67,base:39,levels:9,techno:false}
}
export function seoulRoofHeight(row:SeoulBlock,x:number,z:number){
  const [cx,cz,,,yaw,h]=row,shaft=stationTower(cx,cz)
  if(!shaft)return seoulBuildingHeight(row)
  const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
  const u=(x-cx)*c+(z-cz)*s,v=(z-cz)*c-(x-cx)*s
  return Math.abs(u-shaft.u)<=shaft.w/2&&Math.abs(v-shaft.v)<=shaft.l/2?h:shaft.base
}
export function seoulBuildingHeight(row:SeoulBlock,rng=random(Math.imul(row[0],7819)^Math.imul(row[1],46187)),rural=yeoncheonForm(row)){
  const [,,w,l,,known,use]=row
  return rural?.height??(known||Math.round(use===3?8+rng()*4:Math.min(38,4+rng()*Math.sqrt(w*l)*.54)))
}
const awning=new T.BoxGeometry()
const balcony=0,stairs=1,glass=2,brick=3,shops=4,storage=5,end=6,labels=7,bronze=8,blueGlass=9,tiled=10
// Offices seen from the Line 2 viaduct between Yongdap, Seongsu and Ttukseom
// are a mix of tiled walls with punched windows, ribbon windows, pale or dark
// glass and brick. The shares and tones are estimates from those views, and a
// building without its own survey takes one of them by its map position.
const offices:readonly (readonly [style:number,color:number,gain:number])[]=[
  [tiled,0xf1f1ec,1],[tiled,0xd9d9d4,1],[tiled,0xe6ddcc,1],[tiled,0xb4b6b7,1],
  [shops,0xf2f2ee,1.08],[shops,0xd5d2c8,1],[shops,0xb9c2c6,1],
  [glass,0xd3ecfa,3.6],[glass,0xc6e4de,3],[glass,0xe7edf5,1],
  [glass,0xd8d2c6,2],[brick,0xf0e2d8,1]
]
const towers=[7,7,8,9,10,4,1,8]
const blocks=[0,1,2,3,0,4,5,2,11,11],houses=[0,1,2,3,2]
export const mirrorLayer=6
// A pair of bent, intersecting crowns per instance. Glazing the entire cutout
// with one face normal made backlit leaves appear as solid black rectangles.
// Use a cylindrical lighting gradient and baked occlusion at the base.
export const crowns=[0,1,2,3].map(n=>{
  const g=new T.BufferGeometry()
  const split=n<2?.51:.552,left=n%2?split:0,right=n%2?1:split
  // The trunk in each atlas cell is off-centre. Anchor both arms on the
  // actual root or a second, apparently levitating stem appears on slopes.
  const rootX=[.263,.743,.315,.757][n]
  const positions:number[]=[],colors:number[]=[],uv:number[]=[],indices:number[]=[],normals:number[]=[]
  for(let arm=0;arm<2;arm++){
    for(const v of [0,.42,1])for(const u of [0,.5,1]){
      const a=(u-.5)*(arm?.89:1),b=(u-.5)**2*(arm?-.42:.42)
      const offset=positions.length/3
      positions.push(arm?b:a,v*(arm?.96:1),arm?a:b)
      const lum=(.26+.62*v)*(arm?.95:1)
      colors.push(lum*.96,lum,lum*.91)
      normals.push(arm?0:a,.81,arm?a:0)
      uv.push(u===.5?rootX:u?right:left,n<2?.48+v*(n===1?.377:.52):v*.478)
      if(u&&v)indices.push(offset-4,offset-3,offset,offset-4,offset,offset-1)
    }
  }
  g.setAttribute('position',new T.Float32BufferAttribute(positions,3))
  g.setAttribute('normal',new T.Float32BufferAttribute(normals,3))
  g.setAttribute('color',new T.Float32BufferAttribute(colors,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  g.setIndex(indices)
  return g
})
const treeMatrix=new T.Matrix4(),treeScale=new T.Vector3()
const foliageColors=[0xe4ead5,0xdee5bb,0xb5d5bd,0xe1d99b,0xadd0ac]

export function tree(b:Batch,x:number,y:number,z:number,height:number,rng:()=>number,width=height,thicket=false){
  // Weeping willows are rare in the upland forest. Keep them more
  // frequent in low riverside thickets.
  const shape=crowns[Math.floor(rng()*(y>38&&thicket?3.16:4))]
  const shade=tint(foliageColors[Math.floor(rng()*foliageColors.length)],.39+rng()*.47)
  treeMatrix.makeRotationY(rng()*Math.PI)
  treeMatrix.scale(treeScale.set(width*(.86+rng()*.36),height,width))
  treeMatrix.setPosition(x,y-height*(thicket&&height<6?.27:.078),z)
  if(onStreet(b.kit,x,z,Math.min(2.2,width*.18)))return
  b.add(shape,'Seoul foliage',treeMatrix,shade)
  if(!thicket&&height>4.3&&b.kit.has('Seoul bark')){
    const trunk=new T.Vector3(x,y+height*.29,z)
    const scale=Math.min(height*.016,.167)
    b.rod('Seoul bark',new T.Vector3(x,y-.61,z),trunk,scale,0x574b3f)
    for(const sign of [-1,1]){
      const arm=new T.Vector3(x+sign*width*.124,y+height*.443,z+sign*width*.071)
      b.rod('Seoul bark',trunk,arm,scale*.48,0x63564a)
    }
  }
}
/** A shrub or small tree in an indoor bed. Streets overhead do not matter. */
export function potted(b:Batch,x:number,y:number,z:number,height:number,rng:()=>number,width=height){
  if(!b.kit.has('Seoul foliage'))return
  const shape=crowns[Math.floor(rng()*3)],shade=tint(foliageColors[Math.floor(rng()*foliageColors.length)],1.5+rng()*.7)
  treeMatrix.makeRotationY(rng()*Math.PI)
  treeMatrix.scale(treeScale.set(width,height,width))
  treeMatrix.setPosition(x,y-height*.2,z)
  b.add(shape,'Seoul foliage',treeMatrix,shade)
}
export async function loadSeoulTrees(kit:Surfaces){
  const texture=kit.keep(await new T.TextureLoader().loadAsync('./art/riverside-trees.png'))
  texture.colorSpace=T.SRGBColorSpace;texture.anisotropy=4
  const canopy=new T.MeshStandardMaterial({map:texture,vertexColors:true,alphaTest:.31,roughness:1})
  canopy.onBeforeCompile=shader=>{
    // Translucent leaves receive light from above on both sides of a card.
    shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog).replace('#include <normal_fragment_begin>',`
      #include <normal_fragment_begin>
      normal*=faceDirection;
    `)
  }
  canopy.customProgramCacheKey=()=> 'seoul-canopy'
  kit.set('Seoul foliage',canopy)
  kit.set('Seoul bark',new T.MeshStandardMaterial({roughness:1}))
}

// Bake grain into the colour atlas once, with no additional GPU texture.
function renderGrain(wall:CanvasRenderingContext2D){
  const tile=document.createElement('canvas')
  tile.width=tile.height=64
  const ctx=tile.getContext('2d')!,image=ctx.createImageData(64,64)
  const rng=random(725)
  for(let i=0;i<image.data.length;i+=4){
    image.data[i]=image.data[i+1]=image.data[i+2]=rng()<.6?34:255
    image.data[i+3]=rng()*13
  }
  ctx.putImageData(image,0,0)
  return wall.createPattern(tile,'repeat')!
}

// Two matching sheets. Curtains, blinds, lighting and mullions are painted
// together so light can never spill across a parapet. Modules are four bays
// wide and eight storeys tall. Ichon-ro reference (apartment access side)
// https://map.kakao.com/link/roadview/37.524373,126.956611
function sheets(kit:Surfaces){
  const rng=random(17186)
  let wall!:CanvasRenderingContext2D
  const albedo=kit.keep(canvasMap(2048,1024,c=>{wall=c}))
  const grain=renderGrain(wall)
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
          const lit=rng()<(style===shops?.65:office?.29:style===stairs?.32:.38)
          const color=(office?['#fcc687','#ddf3ff','#f1faff','#c8eafe']:['#f8be7e','#eefcff','#ffdb9c','#ffd89c','#f0ddc0'])[Math.floor(rng()*(office?4:5))]
          const blinds=rng()<(office?.36:.24)?Math.floor(rng()*h*.9):0
          const curtain=!office&&!blinds&&style!==storage&&rng()<.59?(.1+rng()*.36)*w:0
          const fabric=['#efe4d3bf','#ccd6dfee','#bfb8abdc','#aba29ddd'][Math.floor(rng()*4)]
          const scene=.32+rng()*.35,brightness=.32+rng()*.55
          const frame=Math.max(0,a-1)
          fill(frame,b-2,Math.min(128,a+w+1)-frame,h+4,'#73767a')
          fill(a,b-1,w,h+2,office?'#324550':'#dee1df')
          for(let j=0;j<n;j++){
            const left=x+a+j*w/n+1,top=y+b+1,s=w/n-2,t=h-2
            const window=wall.createLinearGradient(left,top,left,top+t)
            window.addColorStop(0,office?'#3c5869':'#485459')
            window.addColorStop(scene-.14,office?'#91b4be':'#8297a0')
            window.addColorStop(scene,office?'#415f69':'#44585c')
            window.addColorStop(1,office?'#203a4a':'#354751')
            wall.fillStyle=window;wall.fillRect(left,top,s,t)
            wall.fillStyle=rng()>.5?'#14253642':'#d8e9ff2a'
            wall.fillRect(left,top,s,t)
            if(lit){
              const glow=light.createLinearGradient(left,top,left,top+t)
              glow.addColorStop(0,color);glow.addColorStop(.46,color+'c5');glow.addColorStop(1,color+'57')
              light.globalAlpha=brightness*(.83+rng()*.17);light.fillStyle=glow
              light.fillRect(left,top,s,t)
              light.globalAlpha=1
              if(office&&blinds<6){light.fillStyle='#e5f7ff';light.fillRect(left+2,top+6,s-4,2)}
            }
            const cover=(u:number,v:number,width:number,height:number,ink:string,shade:string)=>{
              wall.fillStyle=ink;wall.fillRect(left+u,top+v,width,height)
              if(lit){light.fillStyle=shade;light.fillRect(left+u,top+v,width,height)}
            }
            if(office||rng()<.43){
              const shelf=1+rng()*t*.32
              cover(0,t-shelf,s,shelf,'#16212365','#0e0903a0')
              cover(s*.12,t-shelf-2,s*.44,2,'#15212a68','#0006')
            }
            if(blinds){
              cover(0,0,s,blinds,fabric,'#0009')
              for(let i=2;i<blinds;i+=3)cover(0,i,s,1,'#493d324c','#0006')
              cover(0,blinds,s,1,'#343d49a0','#000b')
            }else if(curtain){
              // Keep folds continuous across the sash, leaving the frame dark.
              for(const side of [-1,1]){
                const width=Math.min(s,curtain-(side<0?j:n-1-j)*w/n)
                if(width<=0)continue
                const start=side<0?0:s-width
                cover(start,0,width,t,fabric,'#0006')
                for(let i=1;i<width-1;i+=4)cover(start+i,0,1.3,t,'#40383846','#0006')
              }
            }
            cover(0,0,s,1.5,'#14212e81','#0006')
            wall.fillStyle='#e1f5ff57';wall.fillRect(left,top+2,1,t-2)
          }
        }
        fill(0,0,128,64,['#ebebe5','#e7e6df','#4a646f','#b58874','#bcc1bf','#c2c8c7','#eaedea'][style])
        if(style===balcony||style===stairs||style===end){
          wall.fillStyle=grain;wall.fillRect(x,y,128,64)
          const wash=wall.createLinearGradient(x,y,x,y+64)
          wash.addColorStop(0,'#2625231a');wash.addColorStop(.35,'#524b4000')
          wash.addColorStop(1,'#fff8ed24');wall.fillStyle=wash;wall.fillRect(x,y,128,64)
          for(let i=0;i<10;i++)fill(Math.floor(rng()*122),2,1+rng()*5,4+27*rng(),'#5148390b')
        }
        fill(0,0,128,3,'#2d323835');fill(0,3,128,4,'#24253010')
        switch(style){
          case balcony:
            pane(2,6,70,46,3);pane(74,6,52,46,3)
            light.fillStyle='#000'
            for(let i=0;i<20;i++){
              fill(2+i*6.3,37,1,17,'#a3acad')
              light.fillRect(x+2+i*6.3,y+37,1,17)
            }
            light.fillRect(x,y+36,128,2)
            fill(0,36,128,2,'#c1c9ce');fill(0,53,128,3,'#535f62')
            break
          case stairs:
            pane(3,9,33,25,2);pane(46,9,27,25,2)
            fill(82,0,38,64,'#919ea1');fill(84,0,35,64,'#b7c8cd')
            pane(87,4,29,49,2);fill(119,0,5,64,'#3a3b3c3d')
            if(rng()<.65){
              fill(5,41,19,14,'#c3c8ca');fill(7,43,10,10,'#727c80')
              for(let k=0;k<5;k++)fill(7,43+2*k,10,1,'#acb4b6')
            }
            break
          case glass:
            pane(0,3,64,45,3);pane(64,3,64,45,3)
            fill(0,52,128,2,'#adbac2');fill(0,62,128,2,'#273843')
            break
          case brick:
            for(let j=0;j<16;j++)for(let i=0;i<9;i++){
              const a=16*i-(j%2)*8
              if(a<128)fill(Math.max(0,a),j*4,Math.min(15,128-a,15+a),3,rng()<.4?'#29101138':'#ffc89e40')
            }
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
    // The two unused digit cells hold estate names for Ichon-dong.
    for(const [i,label] of estates.entries()){
      const x=1856+(i%2)*128,y=256+Math.floor(i/2)*64
      wall.fillStyle=['#224369','#286455','#395f8a','#376b57'][i]
      wall.fillRect(x-54,y+7,108,5)
      wall.font='700 27px Seoul,sans-serif'
      wall.fillText(label,x,y+46,107)
    }
    // The last row of the number sheet holds the illuminated fascia
    // panels. Generic shop types only, no invented business names.
    const names=['약 국','부동산','세 탁','카 페','문 구','식 당','편 의 점','안 경']
    const inks=['#277252','#b83a29','#26528b','#453830','#334352','#ae532d','#31707f','#464b55']
    for(const [i,title] of names.entries()){
      const x=1536+i%2*256,y=384+Math.floor(i/2)*32
      for(const ctx of [wall,light]){
        ctx.fillStyle=ctx===wall?inks[i]:'#080b0e';ctx.fillRect(x,y,256,32)
        ctx.font='700 23px Seoul,sans-serif';ctx.textAlign='center'
        ctx.fillStyle=ctx===wall?'#fffcf0':'#d9dfd3';ctx.fillText(title,x+128,y+24)
      }
    }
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
    emissiveMap:mode==='day'?null:tex.emission,emissive:0xffffff,emissiveIntensity:mode==='day'?0:mode==='dusk'?.67:1.72})
  mat.customProgramCacheKey=()=>mode==='day'?'seoul-blocks-day-v5':'seoul-blocks-lit-v5'
  mat.onBeforeCompile=shader=>{
    shader.vertexShader='attribute float sheet; varying vec2 region; varying float solarGlass;\n'+shader.vertexShader.replace('#include <uv_vertex>',`
      #include <uv_vertex>
      solarGlass=sheet>9.5?-3.:sheet>8.5?-1.:sheet>7.5?clamp(.45+position.y*.0021,0.,1.):0.;
      region=sheet>9.5?vec2(3.,0.):sheet>7.5?vec2(2.,0.):vec2(mod(sheet,4.),floor(sheet*.25));
    `)
    shader.fragmentShader='varying vec2 region; varying float solarGlass;\n'+shader.fragmentShader
      .replace('#include <fog_fragment>',skylineFog)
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
        vec4 facade=textureGrad(map,offset,dx,dy);
        if(solarGlass>0.){
          // Solar-control glass has a continuous gold reflection; the
          // office blinds are only faintly visible through its coating.
          float band=fract(vMapUv.y*8.);
          facade.rgb=facade.rgb*.135+vec3(solarGlass*(.56+.23*band));
        }else if(solarGlass<-2.){
          // The masonry sheet with its red clay taken out: glazed tile
          // round the same punched windows, tinted by the vertex colour.
          float clay=smoothstep(.07,.2,facade.r-facade.b);
          facade.rgb=mix(facade.rgb,vec3(mix(.5,facade.r*1.6,.35)),clay);
        }else if(solarGlass<0.){
          facade.rgb=mix(facade.rgb,vec3(.21,.235,.265),.70);
        }
        diffuseColor*=facade;
      `)
      .replace('#include <roughnessmap_fragment>',`
        #include <roughnessmap_fragment>
        if((region.x==2.&&region.y==0.)||(region.x==0.&&region.y==1.))roughnessFactor=.39;
      `)
      .replace('#include <emissivemap_fragment>',mode==='day'?'':`
        totalEmissiveRadiance*=textureGrad(emissiveMap,offset,dx,dy).rgb*(.36+variation.x);
        totalEmissiveRadiance*=mix(vec3(.75,.92,1.11),vec3(1.1,.95,.85),variation.y);
      `)
  }
  return kit.set(id,mat)
}

// Suppress simplified OSM boxes overlapping the full Yongsan station model.
export function stationFootprint(c:Course){
  const station=c.stations.find(s=>s.stop.name==='용산')
  if(!station)return
  const p=c.frame(station.d)
  const offset=(c.line.code.startsWith('Kc')?49:17)*c.dir
  const cx=p.x-p.dz*offset,cz=p.z+p.dx*offset
  return (x:number,z:number,w:number,l:number,yaw:number)=>{
    const dx=x-cx,dz=z-cz
    if(Math.abs(dx)>320||Math.abs(dz)>320)return false
    const cs=Math.cos(yaw),sn=Math.sin(yaw)
    const a=Math.abs(p.dz*cs-p.dx*sn),b=Math.abs(p.dx*cs+p.dz*sn)
    const overlaps=(across:number,along:number)=>
      Math.abs(dx*p.dz-dz*p.dx)<across+(w*a+l*b)/2&&Math.abs(dx*p.dx+dz*p.dz)<along+(w*b+l*a)/2&&
      Math.abs(dx*cs+dz*sn)<w/2+across*a+along*b&&Math.abs(dx*sn-dz*cs)<l/2+across*b+along*a
    // Keep the narrower 14-track approaches clear past the concourse.
    return overlaps(110,123)||overlaps(64,215)
  }
}

// Centres of OSM train_station footprints replaced by purpose-built Kh
// models. Check both coordinates so neighbouring shops stay in the scene.
const gyeonggangHalls=new Map([
  [19917,17469],[24328,18555],[32552,23914],[37770,27806],
  [41055,33456],[45287,33973],[52394,30202],[57521,31471]
])

// Draw a complete tile in one indexed mesh. No extra draw call per apartment,
// projected stair core, window or 동 number. All points are in map metres.
export class SeoulBlocks extends Batch{
  private station=stationFootprint(this.course)
  private fronts?:Storefronts
  private shops?:Shopfronts
  private p:number[]=[]
  private uv:number[]=[]
  private colors:number[]=[]
  private sheet:number[]=[]
  private idx:number[]=[]
  private geometry?:T.BufferGeometry
  private material=''
  private feet:number[]=[]
  private shade:number[]=[]
  private tris:number[]=[]
  private contactGeometry?:T.BufferGeometry
  private point(x:number,z:number,y:number,u:number,v:number,type:number,c:T.Color,f:number){
    this.p.push(x,y,z);this.uv.push(u,v);this.sheet.push(type)
    this.colors.push(c.r*f,c.g*f,c.b*f)
  }
  // Follow the actual triangulated ground at the edges of each footprint.
  private contact(land:SeoulLand,a:T.Vector2,b:T.Vector2,dx:number,dz:number,h:number){
    const distance=a.distanceTo(b),width=Math.min(5.8,1.1+h*.083)
    const count=Math.ceil(distance/9)
    const sample=(x:number,z:number,alpha:number)=>{
      this.feet.push(x,pavement(land,x,z)+.024,z)
      this.shade.push(.012,.019,.026,alpha)
    }
    for(let j=0;j<=count;j++){
      const x=a.x+distance*j/count*dx,z=a.y+distance*j/count*dz
      const k=this.feet.length/3
      sample(x,z,.63)
      sample(x-dz*width*.22,z+dx*width*.22,.32)
      sample(x-dz*width,z+dx*width,0)
      if(j)for(const n of [k,k+1])this.tris.push(n-3,n-2,n,n,n-2,n+1)
    }
  }
  // Local metres along the viaduct towards Hapjeong and across to the east.
  // OSM 3396415965–70, 953204654. Lift shape and braces from Seoul Institute
  // https://data.si.re.kr/photo/05T00202Db2000 . Offsets allow for the road
  // widths in the simulation. The street tile owns both towers, once only.
  dangsanStreet(land:SeoulLand){
    const point=(t:number,s:number,y:number)=>new T.Vector3(-6656+.531*t+.847*s,y,3456-.847*t+.531*s)
    const box=(t:number,s:number,y:number,w:number,h:number,l:number,tone:number,key='base')=>{
      const p=point(t,s,y)
      this.block(key,p.x,y,p.z,w,h,l,tone,-Math.atan2(.531,.847))
    }
    const rng=random(237)
    // Raised brick planters by exit 3 (Seoul Metro lift survey, 2020,
    // public tender 20200802230, page 2). Canopy size is an estimate.
    for(const [t,s] of [[80,-24],[89,-24],[-11,19.5],[9,19.5],[-38,19.5]]){
      const p=point(t,s,0)
      if(onStreet(this.kit,p.x,p.z,1.3))continue
      const base=pavement(land,p.x,p.z)
      box(t,s,base-.06,1.74,1.08,4.52,0x845e4e)
      box(t,s,base+.48,1.82,.11,4.62,0xad8370)
      box(t,s,base+.53,1.47,.08,4.28,0x504a35)
      tree(this,p.x,base+.48,p.z,7.7+rng()*2.7,rng,6.2)
      for(const q of [-1.4,1.4]){
        const a=point(t+q,s,0)
        tree(this,a.x,base+.55,a.z,1.35,rng,1.74,true)
      }
    }
    if(this.course.line.code!=='K2')return
    const st=this.course.stations.find(s=>s.stop.code==='237')
    if(!st)return
    const rail=this.course.frame(st.d-79*this.course.dir).y
    const t=-79,floor=rail-5.05,ceiling=rail-1.4,cream=0xcccac0
    const level=(t:number,s:number)=>{
      const p=point(t,s,0)
      return pavement(land,p.x,p.z)
    }
    for(const sign of [-1,1]){
      const s=sign<0?-24.4:19.6
      const lift=t+3.97,p=point(lift,s,0),base=pavement(land,p.x,p.z)-.41,top=rail+2.6
      const start=-2+sign*9.18,stop=s+sign*6
      const mid=(start+stop)/2,width=Math.abs(stop-start)
      box(t,mid,floor+.15,width,.3,3.88,cream)
      box(t,mid,ceiling-.14,width,.28,3.88,cream)
      for(const side of [-1,1]){
        const edge=t+side*1.81
        const span=side<0?width-3.6:width,centre=start+sign*span/2
        box(edge,centre,floor+.67,span,.84,.22,cream)
        box(edge,centre,floor+2.22,span,2.27,.1,0x617679,'steel')
        const bays=Math.ceil(span/1.21)
        for(let j=0;j<=bays;j++)box(edge,start+sign*span*j/bays,floor+2.21,.12,2.39,.21,cream)
        this.rod('base',point(edge,start+sign*2,ceiling),point(lift-1.75,s+side*1.73,top-.35),.1,cream)
      }
      box(t,stop,floor+1.83,.15,3.6,3.88,cream)
      box(lift,s,(top+base)/2,4.04,top-base,4.04,0x516569,'steel')
      for(const u of [-1.96,1.96])for(const v of [-1.96,1.96])box(lift+u,s+v,(top+base)/2,.46,top-base,.46,cream)
      for(const h of [base+.68,(base+floor)*.5,floor,ceiling,top])box(lift,s,h,4.44,.43,4.44,cream)
      for(const side of [-1,1]){
        for(const u of [-1.63,1.63]){
          this.rod('base',point(lift+side*2.055,s+u,floor),point(lift+side*2.055,s-u,base+.68),.073,0xa09f93)
        }
        box(lift+side*2.04,s,(top+base)/2,.092,top-base,.14,cream)
      }
      box(lift,s,top+.28,4.68,.22,4.68,0x9e9e96)
      box(lift-2.08,s,base+1.63,1.88,2.58,.14,0xabb2b2,'steel')
      // Paved forecourt, tree bench and cycle rails outside the arched exits.
      const kerb=sign<0?-20.65:16.48,span=sign<0?10.8:8.91
      for(let i=0;i<11;i++){
        const u=-94+2*i
        for(let j=0;j<5;j++){
          const v=kerb+sign*span*(j+.5)/5
          box(u,v,level(u,v)-.086,span/5,.294,2,(i+j)%3?0xb5b5ae:0xabaeaa,'cement')
        }
      }
      const v=kerb+sign*1.86,h=level(-86,v),planted=point(-86,v,h)
      tree(this,planted.x,h,planted.z,6.28,rng,4.57)
      for(const j of [-1,1]){
        for(const k of [-1,1])box(-86+k*.83,v+j*.85,h+.27,.092,.54,.091,0x879294,'steel')
        for(const q of [-.14,0,.14])box(-86,v+j*.85+q,h+.55,.121,.085,2.31,0x765546)
        box(-86+j*.99,v,h+.55,1.25,.085,.39,0x765546)
      }
      for(let i=0;i<4;i++){
        const u=-92.9+i*1.12,y=level(u,v)
        for(const j of [-1,1])box(u+j*.41,v,y+.47,.061,.896,.061,0xa9b2b6,'steel')
        box(u,v,y+.9,.061,.061,.87,0xa9b2b6,'steel')
      }
    }
    dangsanWalk(this,land,rail)
    // Irregular low growth along the park path and the perimeter of the
    // transfer centre. Use the full road and water masks before planting.
    for(const [a,s,n] of [[256,32,10],[266,50,10],[282,6,6],[266,-16,8],[278,-35,9],[156,-35,5],[180,-25,3]]){
      for(let i=0;i<n;i++){
        const t=a+i*5.84,v=s+rng()*5.4-2.7,w=4.7+rng()*3.8
        const p=point(t,v,0)
        if(!land.plantingClear?.(p.x,p.z,w))continue
        tree(this,p.x,level(t,v),p.z,6+rng()*4,rng,w)
        for(const j of [-1,1]){
          const u=t+2*j,z=v+rng()*4-2,q=point(u,z,0)
          if(land.plantingClear(q.x,q.z,2.3))tree(this,q.x,level(u,z),q.z,1.4+rng()*1.2,rng,2.3,true)
        }
      }
    }
  }
  building(row:SeoulBlock,ground:number,mode:LightMode,land?:SeoulLand,clear=-Infinity){
    const near=!!land
    const [x,z,w,l,yaw,,use,levels,number,ring]=row
    const angle=yaw*.001
    if(this.station?.(x,z,w,l,angle)||x===-3337&&z===5122)return
    if(this.course.line.code.startsWith('K1')&&gyeonginHallRow(x,z))return
    if(this.course.line.code==='Kh'&&gyeonggangHalls.get(x)===z)return
    if(namedBuilding(this,row,ground,mode))return
    if(this.course.line.code==='K7'&&(
      x===7738&&z===3922||x===7933&&z===3995||x===7976&&z===4008||
      x===7986&&z===4038||x===7960&&z===4058))return // Jabeolle and pool facilities
    // The platform scene builds the Namwirye station building.
    if(this.course.line.code==='K8'&&x===14263&&z===11428)return
    // The platform scene builds Jangam's hall and the depot workshops.
    if(this.course.line.code==='K7'&&(x===6680&&z===-14887||x===6563&&z===-14892||
      x===6583&&z===-15055||x===6528&&z===-14923))return
    // The platform scene builds the iris garden's visitor centre and the
    // Line 1 concourse at Dobongsan.
    if(this.course.line.code==='K7'&&(x===6117&&z===-13712||x===6032&&z===-13634))return
    // The station and embedded service wing at Noryangjin are part of
    // its platform model. Suppress both rectangles at every detail level.
    if((x===-3105&&z===5744||x===-3089&&z===5725)&&this.course.track.han)return
    this.material=seoulFacade(this.kit,mode)
    if(x===-1868&&z===4557)return this.saenamteo(ground,mode)
    const rng=random(Math.imul(x,7819)^Math.imul(z,46187))
    const area=w*l
    const rural=yeoncheonForm(row)
    const shaft=stationTower(x,z)
    const h=shaft?.base??seoulBuildingHeight(row,rng,rural)
    const front=stationFront(x,z)
    const apt=!front&&(use===1||!use&&h>28&&Math.max(w,l)>2*Math.min(w,l))
    const office=!apt&&(use===2||h>=27)
    const hotel=use===2?dragonCity(x,z):undefined
    const bridge=hotel==='bridge'
    const floors=bridge?4:rural?.shed?1:shaft?.levels||levels||Math.max(1,Math.round(h/(office?4:3)))
    const top=ground+h
    const styleSeed=(Math.imul(x>>6,4193)^Math.imul(z>>6,9209))>>>0
    const estate=apt?ichonEstate(x,z):undefined
    const crown=h>=175?towerType(x,z):undefined
    const accent=estate!==undefined?[0x71868b,0x5f8b83,0x8897ab,0x83a46a][estate]:
      [0x8ea0ac,0xa38172,0x627d85,0x7e8685,0x9a8a6d][styleSeed%5]
    const modern=apt&&h>65&&styleSeed%3!==2
    const retail=!rural&&!hotel&&!apt&&use!==3&&h>5&&h<=26&&area>=115
    const site=land&&!rural&&!hotel&&!apt?storefrontSite(row,h):undefined
    const sill=Math.min(h*.1,.68)
    const store=site&&land&&(this.fronts??=new Storefronts()).add(this,site,ground+sill+(h-sill)/floors-.05,land,mode)
    const tenants=land&&!rural&&!hotel&&!apt&&!store&&use!==3?shopsAt(x,z):undefined
    if(land&&tenants?.length){
      const layout=shopLayout(row,tenants,floors)
      if(layout.length)(this.shops??=new Shopfronts()).add(this,layout,ground+sill,(h-sill)/floors,land,mode)
    }
    // Unmapped buildings only receive a generic shop on one street-facing
    // wall. Keep blind ends, back alleys and hillside blocks free of signs.
    let generic=near&&!store&&!tenants?.length&&retail
    const fascia=(Math.imul(x,7573)^Math.imul(z,179))&7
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
    const roof=new T.Color((office?[0x73777d,0x7e8187,0x858781]:[0x507c70,0x767e7a,0x847c76,0x648d83])[styleSeed%(office?3:4)])
    const district=!apt&&!rural&&h<=20&&Math.max(w,l)<=32?roofDistrict(x,z):undefined
    if(district){
      const blue=district==='konkuk'||district==='seongsu'
      roof.set([0x5f947a,0x589875,0x77a98f,0x4b8260,0x649985,0x959996,
        blue?0x3589a6:0x7b9f85,blue?0x497c98:0x9a9489][fascia])
    }
    // Surveyed towers, hotels and station fronts keep their own cladding.
    const plain=office&&!shaft&&!front&&!crown&&!hotel
    const seed=(Math.imul(x,2371)^Math.imul(z,6043))>>>4
    // Lower shops and workshops follow the same views. Half of the small ones stay brick.
    const small=h<14&&area<300,low=!office&&!apt&&!rural&&!shaft&&!front&&!hotel&&use!==3
    const cladding=plain?offices[h>=60?towers[seed%towers.length]:seed%offices.length]:
      low&&!small?offices[blocks[seed%blocks.length]]:
      low&&seed%2?offices[houses[(seed>>1)%houses.length]]:undefined
    if(cladding)color.set(cladding[1]).multiplyScalar(cladding[2])
    if(shaft)color.set(shaft.techno?0xdde1e1:0x9ac9c6)
    if(front){
      color.set(front==='shops'?0xd7c8b7:0xf3f1e9)
      roof.set(0x53806a)
    }
    if(crown)color.set(crown==='parc'?0xacc6d3:crown==='conrad'?0x8b9caa:0xe3f1ff)
    if(hotel)color.set(hotel==='bands'?0xe7f6ff:0xb4cce5)
    if(estate!==undefined)color.set([0xf6f5ea,0xe3efe7,0xf5e9d8,0xf8efd9][estate])
    const plinth=new T.Color(apt?0x8b857d:0x6f6c67)
    const signs=new T.Color(0xffffff)
    const foot=land?outline.map(p=>pavement(land,p.x,p.y)):undefined
    for(let i=0;i<outline.length;i++){
      const a=outline[i],b=outline[(i+1)%outline.length]
      const length=a.distanceTo(b),dx=(b.x-a.x)/length,dz=(b.y-a.y)/length
      if(!length)continue
      if(!bridge&&land&&length>=5&&h>6)this.contact(land,a,b,dx,dz,h)
      const side=apt&&length<Math.min(16,Math.max(w,l)*.55)&&Math.abs(dx*c+dz*s)<.64
      const style=rural?(rural.shed?storage:brick):side?end:apt?(modern&&i%3===1?shops:dx>0?balcony:stairs):use===3?storage:cladding?cladding[0]:office?glass:h<14&&area<300?brick:shops
      const daelim=estate===0&&style===stairs
      const cores=daelim?(number===101?2:number===102?4:3):Math.max(1,Math.round(length/19))
      const units=Math.max(1,Math.round(length/(style===stairs?8:style===glass?7.4:6.2)))
      // Whole modules shift the shader's bay hash between buildings without
      // moving a mullion or changing the number of texture samples.
      const u=Math.floor(rng()*128)*.25,v=Math.floor(rng()*128)*.125
      const wall=(ax:number,az:number,bx:number,bz:number,y:number,high:number,style:number,
        left:number,right:number,low:number,up:number,shade:T.Color,bottom:number)=>{
        const k=this.p.length/3
        this.point(ax,az,y,left,low,style,shade,bottom);this.point(bx,bz,y,right,low,style,shade,bottom)
        this.point(ax,az,high,left,up,style,shade,1);this.point(bx,bz,high,right,up,style,shade,1)
        this.idx.push(k,k+1,k+2,k+1,k+3,k+2)
      }
      // Keep the sill level, but extend the plinth into the terrain
      // beneath each edge. Neither the hillside nor a tunnel floor is flat.
      let base=foot?Math.min(ground,foot[i],foot[(i+1)%foot.length])-2:ground-15
      if(land)for(let d=8;d<length;d+=12)base=Math.min(base,pavement(land,a.x+d*dx,a.y+d*dz)-2)
      const skirt=ground+(bridge?110:Math.min(h*.1,.68))
      if(front&&length>=4){
        // The outer-loop side has white floor bands. Through the inner
        // platform windows the opposite facade has wide, pale vertical fins.
        const piers=front==='piers',lowRise=front==='shops'
        const bays=Math.max(1,Math.round(length/(piers?3.4:5.8)))
        const span=length/bays,step=(top-skirt)/floors
        const short=length<13&&!lowRise
        const trim=(start:number,width:number,y:number,height:number,depth:number,tone:number)=>{
          const mid=start+width*.5
          this.block('base',a.x+dx*mid-dz*depth*.33,y,a.y+dz*mid+dx*depth*.33,width,height,depth,tone,-Math.atan2(dz,dx))
        }
        wall(a.x,a.y,b.x,b.y,skirt,top,lowRise?shops:glass,u,u+bays*.25,v,v+floors*.125,color,.69)
        if(near){
          for(let j=0;j<=bays;j++){
            const width=span*(short?.47:piers?.26:lowRise?.09:.035)
            trim(Math.min(length-width,Math.max(0,j*span-width/2)),width,(skirt+top)/2,top-skirt,
              piers?.44:.23,lowRise?0xbcafa1:0xe0e0d9)
          }
          for(let j=1;j<=floors;j++){
            const high=skirt+step*j
            trim(0,length,high-step*.115,step*(front==='terminal'?.52:short?.43:piers?.21:.36),.29,lowRise?0x967566:0xe1e1d9)
          }
          trim(0,length,top+.41,.86,.46,0xdddeda)
          // Dong Seoul's long east frontage faces Gangbyeon. The coach yard
          // on the west side does not have the same raised public entrances.
          if(front==='terminal'&&length>90&&dz<-.85){
            const yaw=-Math.atan2(dz,dx),plant=random(214)
            const point=(u:number,v:number,y:number)=>new T.Vector3(a.x+dx*u-dz*v,y,a.y+dz*u+dx*v)
            for(const u of [length*.24,length*.67]){
              const panel=(key:string,v:number,y:number,w:number,h:number,l:number,tone:number)=>{
                const p=point(u,v,ground+y)
                this.block(key,p.x,p.y,p.z,w,h,l,tone,yaw)
              }
              for(let j=0;j<7;j++)panel('cement',4.18-j*.33,.169*(j+1)-.47,16,.94,.332,0x969591)
              panel('base',1.03,.57,16,1.226,2.06,0xb7b6ae)
              panel('steel',.26,3.22,16.2,4.06,.27,0x345366)
              for(let j=-4;j<=4;j++){
                const p=point(u+j*1.8,.43,ground+3.16)
                this.block('steel',p.x,p.y,p.z,.083,3.95,.1,0xc6cccc,yaw)
              }
              for(const j of [-1,1]){
                const col=(v:number,y:number)=>point(u+j*7.48,v,ground+y)
                this.rod('cement',col(1.41,1.16),col(1.41,5.22),.52,0xe3e2dc)
                this.rod('steel',col(2.07,2.11),col(4.29,1.02),.042,0xb7c0c2)
                for(let k=0;k<4;k++)this.rod('steel',col(2.07+k*.74,1.18-k*.362),col(2.07+k*.74,2.11-k*.362),.039,0xb7c0c2)
              }
              panel('base',1.14,5.25,17.34,.37,2.48,0xe4e3de)
              panel('lamp',1.52,5.04,13.86,.079,.134,0xffefce)
            }
            for(const u of [8,39,48,87,96]){
              const p=point(u,2.19,0)
              if(onStreet(this.kit,p.x,p.z,1.44))continue
              const y=pavement(land!,p.x,p.z)
              this.block('cement',p.x,y-.07,p.z,5.54,1.11,1.5,0xadaaa1,yaw)
              for(const j of [-1,0,1]){
                const q=point(u+j*1.69,2.19,y)
                tree(this,q.x,y+.49,q.z,j?1.27:5.14,plant,j?1.94:3.72,!!j)
              }
            }
          }
        }
      }else if(daelim){
        // Ichon Daelim's rail-facing elevation has broad white piers,
        // brown lower floors and green heads above the stair windows.
        // https://v.daum.net/v/20180601094405539
        const step=(top-skirt)/floors,span=length/cores
        const brown=new T.Color(0xbd9a85),lime=new T.Color(0xb8cb8e)
        for(let j=0;j<cores;j++){
          const panel=(from:number,to:number,type:number)=>{
            const start=(j+from)*span,stop=(j+to)*span
            const strip=(lo:number,hi:number,tone:T.Color)=>{
              const first=u+j*.25+Math.round(from*10)
              wall(a.x+dx*start,a.y+dz*start,a.x+dx*stop,a.y+dz*stop,
                skirt+lo*step,skirt+hi*step,type,first,first+.25,v+lo*.125,v+hi*.125,tone,lo?.95:.62)
            }
            strip(0,3,brown)
            strip(3,floors-4,color)
            strip(floors-4,floors,type===stairs?lime:color)
          }
          panel(0,.14,balcony)
          panel(.14,.36,end)
          panel(.36,.64,stairs)
          panel(.64,.86,end)
          panel(.86,1,balcony)
          if(near)for(const f of [.245,.755]){
            const offset=(j+f)*span
            for(let k=0;k<floors;k++){
              const y=skirt+(k+.57)*step
              this.block('paint',a.x+dx*offset-dz*.08,y,a.y+dz*offset+dx*.08,.76,.51,.12,0x405159,-Math.atan2(dz,dx))
            }
          }
        }
      }else if(hotel==='fins'&&(w>40?dz<-.9:dz>.9)){
        wall(a.x,a.y,b.x,b.y,skirt,top,end,0,.25,0,.125,new T.Color(0xede4cd),.87)
      }else wall(a.x,a.y,b.x,b.y,skirt,top,hotel?blueGlass:style,u,u+units*.25,v,v+floors*.125,color,.5)
      if(!bridge){
        const low=Math.max(clear,base)
        if(near&&length>=8&&skirt-low>5.5&&!rural){
          // On steep sites the downhill foundation can be several storeys
          // tall. Divide it into concrete lifts with recessed-looking joints
          // in the existing facade mesh, keeping the original footprint.
          const bays=Math.ceil(length/5)
          for(let j=0;j<bays;j++){
            const start=j*length/bays,stop=(j+1)*length/bays
            const panel=(from:number,to:number,y:number,high:number,shade:T.Color,light:number)=>{
              wall(a.x+from*dx,a.y+from*dz,a.x+to*dx,a.y+to*dz,y,high,end,0,.125,0,.125,shade,light)
            }
            const concrete=plinth.clone().multiplyScalar(1.18+((j+styleSeed)%3)*.07)
            panel(start,start+.075,low,skirt,plinth,.45)
            for(let y=skirt;y>low;y-=3.2){
              const bottom=Math.max(low,y-3.2),joint=Math.max(bottom,y-.105)
              panel(start+.075,stop,joint,y,plinth,.45)
              if(bottom<joint)panel(start+.075,stop,bottom,joint,concrete,bottom===low?.38:.83)
            }
          }
        }else wall(a.x,a.y,b.x,b.y,low,skirt,end,0,.125,0,.125,plinth,.34)
      }
      if(generic&&length>7&&onStreet(this.kit,(a.x+b.x)*.5-3.8*dz,(a.y+b.y)*.5+3.8*dx,3.1)){
        generic=false
        const width=Math.min(9.8,length*.84),left=(length-width)*.5
        const sx=a.x+left*dx-.16*dz,sz=a.y+left*dz+.16*dx,yaw=-Math.atan2(dz,dx)
        const col=(fascia%2)*.5,row=(3-Math.floor(fascia/2))*.0625
        const mx=sx+dx*width*.5,mz=sz+dz*width*.5
        wall(sx,sz,sx+dx*width,sz+dz*width,ground+3.1,ground+4.16,labels,col+.006,col+.494,row+.003,row+.059,signs,.87)
        this.block('base',mx,ground+3.02,mz,width+.3,.12,.61,accent,yaw)
        this.block('base',mx,ground+4.23,mz,width+.27,.13,.44,0xcac8bd,yaw)
        // Recessed entrance glazing, stainless frames and a sloping awning.
        // Seoul's older small commercial blocks open directly onto the walk.
        const windowHeight=ground+2.97
        const threshold=Math.min(ground+1.23,Math.max(ground+.21,land!.ground(mx,mz)+.24))
        wall(sx,sz,sx+dx*width,sz+dz*width,threshold,windowHeight,shops,u,u+.25,v,v+.125,signs,.66)
        const count=Math.max(4,Math.round(width/1.24))
        for(let k=0;k<=count;k++){
          const q=width*(k/count-.5)
          this.block('base',mx+q*dx-.069*dz,(windowHeight+threshold)*.5,mz+q*dz+.069*dx,k%2?.064:.105,windowHeight-threshold,.12,0x38464b,yaw)
        }
        const clear=!onStreet(this.kit,mx-1.08*dz,mz+1.08*dx,.16)&&!land!.onTrack(mx,mz,width,3.6,-yaw)
        if(clear){
          const color=[0x356d59,0x99392b,0x255581,0x5a4234,0x48525a,0x983a26,0x3c7375,0x434552][fascia]
          // A level storefront may have its downhill corner above the street.
          // Extend the existing threshold block to meet the rendered slope.
          let foot=threshold-.298
          for(const q of [-width/2,width/2]){
            foot=Math.min(foot,pavement(land!,mx+dx*q-dz*1.19,mz+dz*q+dx*1.19)-.12)
          }
          const sill=threshold-.018
          this.block('base',mx-dz*.56,(sill+foot)/2,mz+dx*.56,width,sill-foot,1.26,0x958e82,yaw)
          // Walk footage in docs/seoul-dangsan.md. Restrict these motifs to
          // unmapped, road-facing retail bays with clear pavement in front.
          const fitting=(key:string,q:number,r:number,y:number,w:number,h:number,l:number,tone:number)=>
            this.block(key,mx+q*dx-r*dz,y,mz+q*dz+r*dx,w,h,l,tone,yaw)
          if(district==='seongsu'){
            for(const j of [-1,1]){
              const q=j*(width/2-.32)
              fitting('base',q,.191,(threshold+ground+4.39)/2,.54,ground+4.39-threshold,.27,0x2b484c)
              for(const v of [-.16,0,.16])fitting('steel',q+v,.36,ground+2.16,.057,3.18,.109,0x536367)
            }
          }else if(district==='konkuk'&&h>6.36){
            const q=width/2-.41
            for(const y of [4.49,5.96])fitting('steel',q,.515,ground+y,.105,.073,1.04,0x35383c)
            fitting('base',q,.766,ground+5.22,.21,1.44,.64,0xcf4344)
            for(const j of [-1,1]){
              fitting('light',q+j*.115,.766,ground+5.22,.023,1.32,.53,mode==='day'?0xeacfc2:0xffdbab)
              for(const y of [4.91,5.22,5.53])fitting('base',q+j*.129,.766,ground+y,.014,.13,.24,0xa53732)
            }
          }else if(district==='changdong'&&fascia%4){
            const q=-width*.265
            fitting('base',q,.64,sill+.43,2.43,.86,.83,0x96352f)
            fitting('steel',q,.64,sill+.903,2.52,.086,.91,0xbec2be)
            for(let i=-2;i<=2;i++)fitting('base',q+i*.472,.64,sill+1.019,.427,.146,.64,i%2?0x9eac53:0xf5c85c)
          }
          if(fascia%4!==0){
            const q=new T.Quaternion().setFromEuler(new T.Euler(.24,yaw,0,'YXZ'))
            this.add(awning,'base',new T.Matrix4().compose(new T.Vector3(mx-.58*dz,ground+2.86,mz+.58*dx),q,
              new T.Vector3(width+.38,.116,1.36)),color)
            this.block('base',mx-1.21*dz,ground+2.64,mz+1.21*dx,width+.38,.23,.076,color,yaw)
            this.block('light',mx-.41*dz,ground+2.71,mz+.41*dx,width*.73,.03,.09,mode==='day'?0xbdb9ad:0xf9d79f,yaw)
          }
        }
      }
      if(apt&&h>28&&length>12){
        // Consistent colour by block, distinct projecting return walls.
        const rot=-Math.atan2(dz,dx),width=Math.min(length*.14,modern?2.5:1.15)
        const x0=a.x+dx*width*.5,z0=a.y+dz*width*.5
        this.block('base',x0,ground+h*.495,z0,width,h*.99,.35,accent,rot)
        if(near&&modern){
          this.block('base',(a.x+b.x)*.5,top-.38,(a.y+b.y)*.5,length,1.16,1.28,accent,rot)
          this.block('base',x0,top+.72,z0,width+.26,2,1.14,accent,rot)
        }
      }
      if(near&&side&&number&&length>7&&h>19){
        const digits=String(number),size=Math.min(1.85,length/(digits.length+1))
        const lo=top-h*.24
        if(estate!==undefined){
          const offset=length/2-size*1.73
          const ax=a.x+offset*dx-.061*dz,az=a.y+offset*dz+.061*dx
          const u=.5+estate%2*.25,v=.5-Math.floor(estate/2)*.125
          wall(ax,az,ax+dx*size*3.46,az+dz*size*3.46,lo+size*1.36,lo+size*3.07,
            labels,u+.005,u+.245,v-.12,v-.005,color,1)
        }
        for(let digit=0;digit<digits.length;digit++){
          const offset=length/2+(digit-digits.length/2)*size
          const ax=a.x+offset*dx-.055*dz,az=a.y+offset*dz+.055*dx
          const n=Number(digits[digit]),left=n%4*.25,up=1-Math.floor(n/4)*.25
          wall(ax,az,ax+dx*size,az+dz*size,lo,lo+size*1.34,labels,left+.01,left+.24,up-.24,up-.01,color,1)
        }
      }
      if(near&&side&&length>9&&h>20){
        const yaw=-Math.atan2(dz,dx)
        this.block('base',a.x+dx*.9-dz*.16,ground+h*.5,a.y+dz*.9+dx*.16,1.8,h+.3,.48,accent,yaw)
        for(let j=1;j<floors;j++)this.block('paint',a.x+dx*.88-dz*.43,ground+(j+.48)*h/floors,a.y+dz*.88+dx*.43,.68,.93,.08,0x293c4b,yaw)
      }
      if(near&&apt&&length>13&&h>18){
        const n=cores
        const yaw=-Math.atan2(dz,dx)
        if(estate!==undefined&&!daelim){
          // The long slabs beside the north abutment have projecting
          // floor edges, with alternating recessed stair / gallery bays.
          const mx=(a.x+b.x)/2,mz=(a.y+b.y)/2
          const projection=estate===1&&style===stairs?1.15:.48
          for(let j=1;j<floors;j++){
            const y=ground+j*h/floors
            this.block('base',mx-dz*projection*.46,y,mz+dx*projection*.46,length+.1,.19,projection+.16,
              j<3?accent:0xd5d6cd,yaw)
            if(projection>1)this.block('base',mx-dz*projection,y+.63,mz+dx*projection,length,.96,.17,0xccd6ce,yaw)
          }
          for(let j=0;j<=n*2;j++){
            const offset=j*length/(n*2)
            this.block('base',a.x+dx*offset-dz*.37,ground+h*.5,a.y+dz*offset+dx*.37,
              j%2?.36:.67,h+.58,projection+.32,j%2?0xf2eee2:accent,yaw)
          }
        }
        for(let j=0;j<n;j++){
          const mid=(j+.5)*length/n
          const mx=a.x+dx*mid,mz=a.y+dz*mid
          if(style===stairs){
            if(daelim){
              for(const sign of [-1,1]){
                const d=sign*length/n*.14
                this.block('base',mx+dx*d-dz*.21,ground+h*.5,mz+dz*d+dx*.21,.34,h,.64,color,yaw)
                this.block('base',mx+dx*d-dz*.31,top-5,mz+dz*d+dx*.31,.54,10,.86,0x9eb671,yaw)
              }
            }else this.block('base',mx-dz*.61,ground+h*.5,mz+dx*.61,2.45,h+1.1,1.42,color,yaw)
            this.block('base',mx+dz*.7,top+1.34,mz-dx*.7,4.3,3.5,5.1,0xafb4ae,yaw)
            this.block('base',mx+dz*.7,top+3.13,mz-dx*.7,4.6,.27,5.5,0x5c6b6c,yaw)
            if(!onStreet(this.kit,mx-2.1*dz,mz+2.1*dx,.7)&&!land!.onTrack(mx,mz,6.2,6.2,-yaw)){
              const pad=land!.ground(mx-1.51*dz,mz+1.51*dx)
              this.block('base',mx-1.42*dz,pad+.081,mz+1.42*dx,4.72,.26,2.97,0x9e978c,yaw)
              this.block('base',mx-1.35*dz,pad+1.44,mz+1.35*dx,1.98,2.43,.18,0x24303a,yaw)
              this.block('base',mx-1.82*dz,pad+3.31,mz+1.82*dx,4.15,.41,2.58,accent,yaw)
              for(const s of [-1,1])this.block('base',mx+s*1.74*dx-2.7*dz,pad+1.64,mz+s*1.74*dz+2.7*dx,.31,3.1,.35,0xafa89f,yaw)
            }
          }else{
            this.block('base',mx-dz*.26,ground+h*.5,mz+dx*.26,.66,h+.38,.8,color,yaw)
          }
        }
      }
      if(near&&!rural&&!front&&length>6){
        this.block('base',(a.x+b.x)/2,top+(district?.33:.14),(a.y+b.y)/2,length+.21,district?.76:.36,.44,color,-Math.atan2(dz,dx))
      }
    }
    if(near||shaft||h<20||!ring){
      const k=this.p.length/3
      for(const point of outline)this.point(point.x,point.y,top,.03,.03,end,roof,1)
      if(!ring)this.idx.push(k,k+1,k+2,k,k+2,k+3)
      else for(const face of T.ShapeUtils.triangulateShape(outline,[]))this.idx.push(k+face[0],k+face[1],k+face[2])
    }
    if(near&&!ring&&!hotel&&!rural&&estate!==0&&w>7&&l>6){
      const roofBox=(u:number,v:number,y:number,width:number,height:number,depth:number,tone:number)=>
        this.block('base',x+c*u-s*v,top+y,z+s*u+c*v,width,height,depth,tone,-angle)
      const coreW=Math.min(6,w*.34),coreL=Math.min(6,l*.45)
      roofBox(0,0,1.2,coreW,2.65,coreL,0xa4a29c)
      if(district&&w<30){
        roofBox(0,0,2.58,coreW+.28,.16,coreL+.28,roof.getHex())
        roofBox(0,-coreL*.5,1.12,1.14,2.25,.14,0x525c5c)
        if(w>=12&&l>=9&&fascia<=3){
          const u=w*.35,v=-l*.27
          roofBox(u,v,.31,1.45,.66,2.82,0xa48c78)
          const garden=random(x)
          for(const offset of [-.71,.71]){
            tree(this,x+c*u-s*(v+offset),top+.57,z+s*u+c*(v+offset),1.5,garden,1.76)
          }
        }
      }
      if(front==='piers'){
        // Stainless rooftop tank, pipe stand, and planted terrace.
        const tank=(h:number)=>new T.Vector3(x+c*5-s*3,top+h,z+s*5+c*3)
        roofBox(5,3,.32,2.95,.66,2.95,0x696b69)
        this.rod('base',tank(.6),tank(2.68),1.29,0xc0bfba)
        for(const level of [.67,1.72,2.67])this.rod('steel',tank(level),tank(level+.095),1.34,0x747771)
        roofBox(-4.8,-4.8,.3,5.7,.62,1.43,0x96785d)
        const garden=random(x)
        for(let i=0;i<5;i++){
          const offset=-7+i*1.1
          tree(this,x+c*offset+s*4.8,top+.5,z+s*offset-c*4.8,1.6+garden()*.8,garden,1.8)
        }
        for(const u of [2,6])for(const v of [-5.9,-3.8])roofBox(u,v,1.22,.12,2.5,.12,0x694f40)
        for(const v of [-5.9,-3.8])roofBox(4,v,2.47,4.7,.17,.17,0x826550)
        for(let i=0;i<9;i++)roofBox(1.8+i*.55,-4.85,2.61,.18,.16,2.94,0x8e6b51)
      }
      for(let i=0;i<Math.min(3,w/8);i++){
        const offset=i*1.58-w*.23
        roofBox(offset,l*.31,.58,1.36,1.18,.75,0xd4d5ce)
      }
      if(w>=30&&l>=14&&!crown){
        // Leave the stair core and condenser access lane clear. Low modular
        // banks are illustrative, not surveyed equipment or extra storeys.
        roofBox(0,0,2.59,coreW+.42,.16,coreL+.42,0xd7d5cb)
        roofBox(0,-coreL*.5,1.12,1.25,2.24,.14,0x535e60)
        const sign=(x+z)&1?1:-1
        const span=Math.min(16,w*.5-6),u=sign*(4.4+span*.5)
        if(!apt&&l>=18&&fascia<4){
          for(const v of [-3.2,0,3.2]){
            roofBox(u,v,.24,span,.43,2.42,0x838d91)
            for(let j=-1;j<=1;j++)
              roofBox(u+j*span/3,v,.5,span/3-.13,.11,2.23,0x314e66)
          }
        }else{
          const count=Math.min(4,Math.floor(span/3))
          roofBox(u,0,.16,count*3,.32,3.65,0x666b68)
          for(let j=0;j<count;j++){
            const q=u+(j-(count-1)*.5)*3
            roofBox(q,0,.99,2.42,1.35,3.08,0xc3c3b9)
            for(const v of [-.71,.71])roofBox(q,v,1.68,1.51,.07,1.15,0x4b5659)
          }
        }
      }
    }
    if(shaft){
      const {u,v,w:width,l:depth,techno}=shaft
      const cx=x+c*u-s*v,cz=z+s*u+c*v,height=row[5]-h
      this.building([cx,cz,width,depth,yaw,height,2,levels!-floors],top,mode,undefined,top-.1)
      const panel=(i:number,j:number,y:number,a:number,b:number,d:number,tone:number)=>
        this.block('base',cx+c*i-s*j,top+y,cz+s*i+c*j,a,b,d,tone,-angle)
      if(techno){
        for(let j=0;j<=6;j++){
          const q=(j-3)*width/6
          for(const side of [-1,1])panel(q,side*depth/2,height/2,1.15,height,1.28,0xe2dccc)
          panel(q,0,height+3.2,1.45,6.4,1.34,0xdcd8c5)
          panel(q,0,height+6.4,1.45,1.4,depth+1,0xe2dccc)
          for(const side of [-1,1])panel(q,side*depth/2,height+3.2,1.45,6.4,1.34,0xdcd8c5)
        }
        panel(width*.44,0,height*.5,width*.13,height+2,depth+1.7,0xd9d6ca)
      }else{
        for(const side of [-1,1])for(const q of [-.29,.09,.22]){
          panel(side*width*.5,q*depth,height*.5,.4, height,1.1,0xafc3c4)
        }
        if(near)for(let i=0;i<4;i++)for(let j=0;j<5;j++){
          panel(50+i*9,19+j*3,.46,8.65,.32,2.8,0x394f60)
        }
      }
    }
    if(h>65&&!bridge){
      this.block('red',outline[0].x,top+.53,outline[0].y,.68,.58,.68,0xff6561)
    }
    if(estate===0)ridgeRoof(this,row,top)
    if(rural)ruralRoof(this,row,top,rural.spans,rural.shed)
    if(hotel)hotelTrim(this,row,ground)
    if(crown)officeCrown(this,row,ground,mode)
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
    const color=new T.Color(mode==='night'?0xad8054:0xffb75e)
    const c=Math.cos(.67),s=Math.sin(.67),x=-3337,z=5122
    this.block('base',x,base-4,z,64,11,45,0x756754,.67)
    this.block('base',x,base+1.58,z,66,.48,47,0xbea684,.67)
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
          this.point(x+dx*c+dz*s,z-dx*s+dz*c,j<2?y:y+4.1,u,v,bronze,color,side%2?1.15:.82)
        }
        this.idx.push(k,k+1,k+2,k+1,k+3,k+2)
      }
      this.block('paint',x,y,z,62.28,.34,depth+.2,0x80552a,.67)
    }
    for(let i=-10;i<=10;i++)for(const sign of [-1,1]){
      const offset=sign*14.11
      this.block('base',x+i*3*c+offset*s,base+151,z-i*3*s+offset*c,.19,190,.26,0x977449,.67)
    }
    this.block('steel',x,base+248,z,60,4,27,0x875728,.67)
    this.block(mode==='day'?'paint':'light',x,base+250,z,61,.7,28,0xf9a148,.67)
    this.block('steel',x,base+251,z,38,2,21,0x594231,.67)
    for(const end of [-1,1])this.block('red',x+end*16*c,base+252,z-end*16*s,.92,.9,.92)
  }
  courtyard(row:SeoulBlock,land:SeoulLand,clearance:Clearance){
    const [x,z,width,length,yaw,height,kind]=row
    if(kind!==1||height<18||width<21)return
    const rng=random(x*12787+z*1283)
    const a=yaw*.001,c=Math.cos(a),s=Math.sin(a)
    for(const side of [-1,1]){
      const offset=(length*.5+4.8)*side
      for(let i=4;i<width;i+=7+rng()*6){
        const tx=x+c*(i-width*.5)-s*offset,tz=z+s*(i-width*.5)+c*offset
        const y=land.ground(tx,tz)
        if(clearance.floor(tx,tz,8,8,a)>y||land.onTrack(tx,tz,8,8,a)||onStreet(this.kit,tx,tz,2))continue
        tree(this,tx,y,tz,5+rng()*5,rng)
        // Underplanting is lower and set back towards the plinth.
        for(const d of [-1.7,1.7]){
          const u=tx+d*c+side*1.75*s,v=tz+d*s-side*1.75*c
          tree(this,u,land.ground(u,v),v,1.55+rng()*1.6,rng,3.6,true)
        }
      }
    }
  }
  // Ichon-ro runs immediately west of the tracks, screened by posts,
  // steel lower panels and a row of trees behind the wall.
  // https://map.kakao.com/link/roadview/37.524566,126.957342
  ichon(land:SeoulLand,clearance:Clearance,roads:Batch,parked:Batch){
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
        tree(this,tx,base,tz,7.8+rng()*4.6,rng)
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
    // Dense riverside willows beside the walking and cycling paths under
    // the north approach. https://map.kakao.com/link/roadview/37.52315,126.95524
    const bank=[[-2184,4615],[-2103,4680],[-1987,4713],[-1939,4767],[-1902,4801],[-1848,4847],[-1779,4872],[-1709,4897]]
    for(let j=1;j<bank.length;j++){
      const [x,z]=bank[j-1],[u,v]=bank[j]
      const span=Math.hypot(u-x,v-z),dx=(u-x)/span,dz=(v-z)/span
      for(let d=0;d<span;d+=2.3+rng()*2.3){
        const offset=4+rng()*9
        const a=x+dx*d-dz*offset,b=z+dz*d+dx*offset
        const y=land.ground(a,b)
        if(y<5.9||land.water(a,b))continue
        const height=clearance.floor(a,b,12,12,0)!==-Infinity?3.2:5+rng()*8
        tree(this,a,y,b,height,rng,height*1.2,true)
        tree(this,a+1,y,b+1,2+rng()*2,rng,5,true)
      }
    }
    // Angled parking courts between the Daelim blocks and Ichon-ro.
    for(let i=0;i<38;i++){
      const x=-2009+i*1.95,z=4528+i*1.93,y=land.ground(x,z)
      const angle=.781
      this.block('base',x,y-.62,z,2.79,1.7,12.8,0x57585a,-angle)
      for(const sign of [-1,1]){
        const a=x-sign*2.76,b=z+sign*2.76
        if(i%8===0){
          roads.block('steel',a,y+3.5,b,.12,6.9,.12,0x808485)
          roads.block('lamp',a,y+7,b,.35,.15,.9,0xffce8d,-angle)
          continue
        }
        if(rng()>.7)continue
        const col=[0xd6d6d1,0x334457,0x99968e,0x343537,0xc9cbcb][Math.floor(rng()*5)]
        land.traffic?.park(parked,a,y+.24,b,-angle+(sign<0?Math.PI:0),col,rng()>.63)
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
    if(this.feet.length){
      const key='Seoul contact'
      if(!this.kit.has(key))this.kit.set(key,new T.MeshBasicMaterial({vertexColors:true,transparent:true,
        depthWrite:false,polygonOffset:true,polygonOffsetFactor:-1,polygonOffsetUnits:-1}))
      const g=this.contactGeometry=new T.BufferGeometry()
      g.setAttribute('position',new T.Float32BufferAttribute(this.feet,3))
      g.setAttribute('color',new T.Float32BufferAttribute(this.shade,4))
      g.setIndex(this.tris)
      this.group.add(new T.Mesh(g,this.kit.material(key)))
      this.feet=[];this.shade=[];this.tris=[]
    }
    this.fronts?.finish(this)
    this.shops?.finish(this)
    super.finish()
    this.group.traverse(o=>o.layers.enable(mirrorLayer))
    return this
  }
  override dispose(){
    this.fronts?.dispose();this.shops?.dispose()
    this.geometry?.dispose();this.contactGeometry?.dispose()
    super.dispose()
  }
}
