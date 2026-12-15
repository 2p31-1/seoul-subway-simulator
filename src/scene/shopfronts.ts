import * as T from 'three'
import {canvasMap,type LightMode} from './materials.ts'
import {pavement} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'
import {CafeFronts} from './korean-cafes.ts'
import type {Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import type {SeoulBlock} from './seoul-facades.ts'
import type {ShopSite,ShopKind} from './shop-map.ts'

type Front={
  x:number,z:number,angle:number,width:number,offset:number,edge:number,
  name:string,kind:ShopKind,density:number,floor:number,floors:number,known:boolean,seed:number
}
const cafes=(k:ShopKind)=>k==='cafe'||k==='bakery'
const upstairs=(k:ShopKind)=>k==='clinic'||k==='beauty'||k==='service'||k==='bar'

// Reported floors win. For untagged tenants keep the entrance businesses on
// the ground floor, fitting neighbouring shops side by side where possible.
// Coordinates use the same clockwise edges as the convenience store data.
export function shopLayout(row:SeoulBlock,sites:readonly ShopSite[],floors:number){
  const [x,z,w,l,yaw,,use,,,outline]=row
  const placed:Front[]=[]
  if(outline||use===1||use===3||floors<1)return placed
  const rank=(p:ShopSite)=>p[4]?0:cafes(p[6])?1:upstairs(p[6])?3:2
  for(const p of [...sites].sort((a,b)=>rank(a)-rank(b))){
    const [bx,bz,edge,offset,level,name,kind,density]=p
    if(x!==bx||z!==bz||level<0||level>floors||!name)continue
    const length=edge%2?l:w,depth=edge%2?w:l
    // The offline road/footprint test clears an 8 x 2 metre bay. Include
    // end caps, overhanging awnings and the projecting sign in that limit.
    const width=Math.min(7.72,length-2*Math.abs(offset)-.4)
    if(width<(cafes(kind)?6:4.72))continue
    const limit=level?1:Math.min(floors,1+density+(upstairs(kind)?1:0))
    const start=level||(upstairs(kind)&&density>0&&floors>1?2:1)
    for(let i=0;i<limit;i++){
      const floor=level||1+(start+i-1)%limit
      if(placed.some(s=>s.edge===edge&&s.floor===floor&&Math.abs(s.offset-offset)<8))continue
      const angle=yaw*.001+(edge-2)*Math.PI/2,c=Math.cos(angle),s=Math.sin(angle)
      let seed=(Math.imul(x,347)^Math.imul(z,129)^Math.imul(offset,193)^floor)>>>0
      for(let j=0;j<name.length;j++)seed=(Math.imul(seed,31)+name.charCodeAt(j))>>>0
      const options=schemes[kind].length
      if(options>1&&placed.some(p=>p.edge===edge&&p.floor===floor&&p.kind===kind&&
        Math.abs(p.offset-offset)===8&&p.seed%options===seed%options))seed++
      placed.push({x:x+c*offset-s*depth*.5,z:z+s*offset+c*depth*.5,angle,width,
        name,kind,density,floor,floors,known:level>0,seed,edge,offset})
      break
    }
  }
  return placed
}

// Sign proportions, lettering density and arrangements observed in Seoul.
// Ground-floor food alley at night https://www.foodnews.co.kr/news/articleView.html?idxno=112713
// Stacked medical signs https://www.ohmynews.com/NWS_Web/View/at_pg.aspx?CNTN_CD=A0002145034
// Projecting signs in Jongno https://www.mk.co.kr/news/economy/11213949
const categories:Record<ShopKind,string>={
  pharmacy:'약국',clinic:'의원',restaurant:'식당',fastfood:'푸드',bar:'주점',market:'마트',
  bank:'은행',beauty:'뷰티',fashion:'패션',estate:'부동산',laundry:'세탁',service:'서비스',
  cafe:'카페',bakery:'베이커리',retail:'매장'
}
const descriptor=/이비인후과|가정의학과|치과|한의원|의원|약국|필라테스|피트니스|휘트니스|스튜디오|학원|노래방|안경|카센터|사진관|미용실|헤어|정육점|공인중개사|부동산|만두|닭강정|칼국수|우동|중화요리|감자탕|닭갈비|국밥|삼겹살|추어탕|김밥|치킨|피자|버거|맥주|곱창|회관|냉면/
const paper=0xfff3d9,ink=0x252735
const schemes:Record<ShopKind,number[][]>={
  pharmacy:[[0xf6f9ed,0xc32430,0x247d56],[0x236b54,0xfffcf5,0xdc343a]],
  clinic:[[0xf2f6f5,0x244766,0x2b9195],[0x264461,0xfff9ec,0x58b7ba]],
  restaurant:[[0x392e29,paper,0xcd4731],[0x9b2923,paper,0xe9a943],[0xe6dbbd,ink,0xb6331c],
    [0x222526,0xf5dfae,0xff603a],[0xd48435,0x292428,0xb82d20],[0x5a231f,0xffefcb,0xd6af63]],
  fastfood:[[0xb32124,paper,0xffb11c],[0xfac442,ink,0xb5232e]],
  bar:[[0x20202c,0xffca48,0xff4757],[0x292c37,0xffe1bc,0xe74f31],[0x162739,0x8beafe,0x378fc1]],
  market:[[0x156847,0xf9f4cd,0xf45135],[0xf3c431,ink,0x32814a]],
  bank:[[0x1c5186,0xf1faff,0x39a2b6],[0xf8f5ed,0x24447b,0x1394a4]],
  beauty:[[0xf2ddd2,0x3d272f,0xa85575],[0x382f34,paper,0xb7967f]],
  fashion:[[0x292728,0xfff9f1,0x94745a],[0xf4eee7,ink,0xcfb9ad]],
  estate:[[0xf5c92a,ink,0xba1c22],[0xf4f1dc,0xc51e21,0x226f9d]],
  laundry:[[0xd4eff0,0x125799,0x2b9291]],service:[[0x222e47,0xeaf7ff,0x2da99c],[0xedefec,ink,0xfa6142]],
  cafe:[[0x342e2a,paper,0x9d7457]],bakery:[[0x243751,paper,0xb88552]],
  retail:[[0x354957,paper,0x6a9eaa],[0xf1ebe4,ink,0xb3433b],[0x712935,paper,0xbe6658]]
}
const palette=(s:Front)=>schemes[s.kind][s.seed%schemes[s.kind].length]
const css=(v:number)=>'#'+v.toString(16).padStart(6,'0')
// A cell contains a horizontal fascia, a two-sided blade and, at street
// level, a shop interior behind the entrance. Each streamed tile owns one
// canvas sized to its tenants and releases it when the tile leaves view.
const cellW=288,cellH=116
function lettering(c:CanvasRenderingContext2D,s:Front){
  const [base,fg,accent]=palette(s).map(css),{kind,name,seed,floor}=s
  const dining=['restaurant','fastfood','bar'].includes(kind)
  const rect=(x:number,y:number,w:number,h:number,color:string)=>{
    c.fillStyle=color;c.fillRect(x,y,w,h)
  }
  const label=(x:number,y:number,size:number,width:number,color:string,text:string,serif=false)=>{
    c.font=(serif?'800 '+size+'px "AppleMyungjo", Batang, serif':'900 '+size+'px Seoul, "Malgun Gothic", sans-serif')
    c.fillStyle=color;c.fillText(text,x,y,width)
  }
  const circle=(x:number,y:number,r:number,color:string)=>{
    c.fillStyle=color;c.beginPath();c.arc(x,y,r,0,2*Math.PI);c.fill()
  }
  c.textAlign='center';c.textBaseline='middle'
  rect(0,0,cellW,floor===1?cellH:cellH*.5,base)
  const title=name.match(descriptor)?.[0]??categories[kind]
  rect(0,0,240,4,'#ffffff1d');rect(0,36,240,4,'#10142135')
  if(kind==='clinic'||kind==='pharmacy'){
    circle(23,20,14,accent)
    rect(14,17,18,6,'#fff');rect(20,11,6,18,'#fff')
  }else if(dining||kind==='market'){
    const x=seed%2||s.known&&floor>1?20:220
    circle(x,20,14,accent)
    if(kind==='restaurant'){
      c.fillStyle='#fffae7';c.beginPath();c.arc(x,20,9,0,Math.PI);c.fill()
      rect(x-10,19,20,2,'#fffae7');rect(x-4,28,8,1.5,'#fffae7')
      for(const q of [-5,0,5])rect(x+q,11+Math.abs(q)*.5,1.8,5,'#fffae7')
    }else label(x,21,14,23,'#fff7dc',kind==='bar'?'BAR':title,true)
  }else{
    rect(2,34,236,4,accent);rect(4,3,54,2,accent)
  }
  const right=s.known&&floor>1
  const center=(dining||kind==='market')&&seed%2===0&&!right?103:
    kind==='pharmacy'||kind==='clinic'||dining||kind==='market'?138:120
  const titleAt=(y:number,color:string)=>label(center-(right?13:0),y,name.length<=6?29:25,
    right?155:185,color,name,dining&&seed%3!==0)
  titleAt(21.7,'#10131888');titleAt(20,fg)
  if(right){
    rect(208,6,28,28,accent)
    label(222,20,17,24,'#fff',floor+'F')
  }
  // The tall side sign uses the category for long names, avoiding clipped
  // branch names and unreadable strings of tiny syllables at rail speed.
  if(floor>1)c.scale(1,.5)
  rect(246,0,42,116,base);rect(248,2,38,5,accent);rect(248,109,38,5,accent)
  const short=name.replace(/\s/g,'')
  if((title==='매장'||title==='서비스')&&short.length>5){
    c.save();c.translate(267,58);c.rotate(-Math.PI/2)
    label(0,0,20,94,fg,name);c.restore()
  }else{
    const blade=short.length<=5&&/^[가-힣]+$/.test(short)?short:title
    const step=Math.min(30,98/blade.length)
    for(let i=0;i<blade.length;i++){
      label(267,59+(i-(blade.length-1)*.5)*step,step*.94,32,fg,blade[i],dining)
    }
  }
  if(floor>1)return
  const warm=dining||kind==='beauty'
  rect(0,41,242,75,warm?'#433832':'#7d878b')
  rect(0,48,242,56,warm?'#76513b':'#afbab8')
  if(dining){
    rect(0,60,242,8,'#463429')
    for(let j=0;j<21;j++){
      const x=7+11*j
      rect(x,61,9,6,'#c4aa82')
      rect(x+1,62,7,1.5,'#faf6e3')
      rect(x+2,65,5,1,'#4b3e33')
    }
    const tables=4+seed%3
    for(let j=0;j<tables;j++){
      const x=12+j*220/tables
      circle(x,56,12,'#ffb2473d');circle(x,56,7,'#ffba4c66')
      rect(x,42,1,13,'#191c20');circle(x,57,4,'#ffdc93')
      rect(x-7,53,14,5,'#272424')
      rect(x-9,80,18,23,'#392b26')
      rect(x+12,71,12,23,'#e9dabc')
      rect(x+15,74,6,10,'#b33c2a')
      rect(x+3,81,4,6,'#213f33');rect(x+4,78,2,4,'#213f33')
      rect(x+3,82,4,3,'#e4dbcb')
      rect(x+32,72,11,15,'#312e2b');rect(x+33,73,9,12,'#d9be8c')
    }
    rect(0,87,242,4,'#bc925c');rect(0,91,242,21,'#4a332b')
    for(let i=0;i<20;i++)rect(i*12,92,1,20,'#362c29')
  }else{
    for(let j=0;j<5;j++)rect(10+j*49,47,25,2,'#fffce9')
    for(let i=0;i<5;i++){
      const x=i*50
      rect(x,55,43,48,'#51575b')
      if(kind==='beauty'||kind==='fashion'){
        rect(x+4,57,35,39,'#ab988a')
        rect(x+1,87,41,16,'#573e36')
        rect(x+7,59,1,25,'#ffe7ba')
      }else for(let j=0;j<4;j++){
        const y=58+j*11
        for(let k=0;k<7;k++){
          const u=x+k*6+2,code=(k*(j+3)+i+seed)%6
          const color=['#d49e85','#4773a0','#f8ebd9','#4b957e','#e1ad40','#bd4943'][code]
          rect(u,y+code%3,5,8-code%3,color)
          rect(u,y+3,4,3,'#ffffffbf')
          rect(u+1,y+4,2,1,'#1d202560')
        }
        rect(x,y+8,43,2,'#ece0cc')
      }
    }
  }
  // Diagonal reflection and window decals are behind the mullions.
  c.beginPath();c.moveTo(0,41);c.lineTo(205,41);c.lineTo(0,90)
  c.fillStyle='#dcefff2b';c.fill()
  if(kind==='estate'){
    for(let j=0;j<3;j++)for(let i=0;i<6;i++){
      const x=5+i*17,y=71+j*12
      rect(x,y,16,11,'#f6f0d4');rect(x,y,16,3,i%2?accent:'#3581ad')
      rect(x+2,y+5,12,1,'#6f6f68');rect(x+2,y+7,8,1,'#6f6f68')
    }
  }else{
    rect(11,67,32,30,'#eeeeeb');rect(12,68,30,28,base)
    label(27,82,kind==='pharmacy'?23:13,27,fg,kind==='pharmacy'?'약':title)
    if(dining&&seed%3!==1){
      for(let j=0;j<2;j++){
        const x=188+j*27
        rect(x,67,24,31,'#faf1db');rect(x+1,68,22,5,accent)
        circle(x+12,84,9,'#422e23');circle(x+12,84,7,j?'#cb5d34':'#e69b4f')
        for(let k=0;k<6;k++)circle(x+12+Math.cos(k)*5,84+Math.sin(k)*4,1.5,k%2?'#479048':'#fdefb3')
        rect(x+5,94,14,2,'#402f2c')
      }
    }
  }
}

const shade=new T.BoxGeometry()
// Continue the threshold to the limit of the cleared frontage. Follow
// both components of the local pavement gradient on hillside streets.
function apron(b:Batch,s:Front,land:SeoulLand,start:number){
  const {x,z,angle,width}=s,c=Math.cos(angle),d=Math.sin(angle)
  const X=(u:number,v:number)=>x+c*u-d*v,Z=(u:number,v:number)=>z+d*u+c*v
  const end=1.96
  if([-width/2,0,width/2].some(u=>onStreet(b.kit,X(u,end),Z(u,end),.04)))return
  const y=(u:number,v:number)=>pavement(land,X(u,v),Z(u,v))
  const depth=end-start,mid=(start+end)*.5,span=(width+.2)/4
  const matrix=new T.Matrix4()
  for(let i=0;i<4;i++){
    const u=(i-1.5)*span,dh=y(u+span*.5,mid)-y(u-span*.5,mid),dv=y(u,end)-y(u,start)
    matrix.set(c*span,0,-d*depth,X(u,mid),dh,.18,dv,y(u,mid)-.033,d*span,0,c*depth,Z(u,mid),0,0,0,1)
    b.add(shade,'base',matrix,i%2?0xb7b4ae:0xbcbab4)
  }
}
type Panel=[number,number,number,number]
export class Shopfronts{
  private coffee?:CafeFronts
  private tenants:{front:Front,start:number}[]=[]
  private points:number[]=[]
  private uv:number[]=[]
  private mode:LightMode='day'
  private mesh?:T.Mesh<T.BufferGeometry,T.MeshStandardMaterial>
  add(b:Batch,sites:Front[],skirt:number,pitch:number,land:SeoulLand,mode:LightMode){
    this.mode=mode
    for(const s of sites){
      const ceiling=skirt+s.floor*pitch-.05
      if(s.floor===1&&cafes(s.kind)&&(this.coffee??=new CafeFronts()).add(b,s,ceiling,land,mode)){
        apron(b,s,land,1.42)
        continue
      }
      this.shop(b,s,ceiling,pitch,land)
    }
  }
  private shop(b:Batch,s:Front,ceiling:number,pitch:number,land:SeoulLand){
    const {x,z,width:w,angle,floor,seed,density}=s
    if(land.onTrack(x,z,w+.5,3.4,angle)||land.water(x,z))return
    const dx=Math.cos(angle),dz=Math.sin(angle)
    const X=(u:number,v:number)=>x+dx*u-dz*v,Z=(u:number,v:number)=>z+dz*u+dx*v
    const clear=(v:number)=>[-w/2,0,w/2].every(u=>!onStreet(b.kit,X(u,v),Z(u,v),.09))
    if(!clear(.48))return
    const ground=floor===1,wide=clear(1.52)
    const [tone,,accent]=palette(s),frame=seed%3===1?0x34373b:0x514941
    const box=(u:number,v:number,y:number,width:number,depth:number,height:number,color:number,key='base')=>
      b.block(key,X(u,v),y,Z(u,v),width,height,depth,color,-angle)
    const panel=(u:number,v:number,y:number,width:number,height:number,[a,r,c,d]:Panel,turn=0)=>{
      const cx=X(u,v),cz=Z(u,v),e=Math.cos(angle+turn)*width*.5,f=Math.sin(angle+turn)*width*.5
      for(const q of [-1,1])for(const k of [-1,1]){
        this.points.push(cx+e*k,y+q*height*.5,cz+f*k)
        this.uv.push(a+(k<0?0:c),r+(q>0?0:d))
      }
    }
    let high=0,low=0
    if(ground){
      const grades=[]
      for(const u of [-w/2,0,w/2])for(const v of [0,wide?.84:.39])grades.push(pavement(land,X(u,v),Z(u,v)))
      low=Math.min(...grades)
      high=Math.max(...grades)+.105
      if(high-low>.84||ceiling-high<2.46)return
      ceiling=Math.min(ceiling,high+4.1)
    }else if(pitch<1.9)return
    this.tenants.push({front:s,start:this.uv.length})
    const h=ground?Math.min(.93,(ceiling-high)*.25):Math.min(.95,pitch*.31)
    const head=ceiling-h
    const v=ground?.37:.21
    box(0,v*.5-.01,ceiling-h/2,w,v+.02,h,tone)
    panel(0,v+.009,ceiling-h/2,w-.06,h-.035,[3,2,234,36])
    box(0,v-.11,ceiling-h-.036,w+.04,.27,.072,frame)
    if(wide&&(density===2||density===1&&seed%3!==0||s.kind==='pharmacy')){
      // Anchor the blade within its storey, with room for a neighbour above.
      const extent=ground?Math.min(1.38,ceiling-high-2.07):Math.min(2.56,pitch-.42)
      const offset=(ground&&seed%2?1:-1)*(w*.5-.24)
      const span=ground?.65:.89,mid=ceiling-.11-extent*.5
      if(extent>.6){
        box(offset,.38,mid,.091,.79,extent*.66,frame)
        box(offset,1.02,mid,.173,span,extent,tone)
        for(const side of [-1,1]){
          panel(offset+side*.092,1.02,mid,span-.035,extent-.036,ground?[248,2,38,112]:[248,1,38,56],-side*Math.PI*.5)
        }
      }
    }
    if(!ground)return
    const height=head-high,mid=high+height*.5
    const glass=wide?.47:.28,door=(seed%3-1)*Math.min(2.1,w*.5-1.32)
    const depth=wide?.91:.39
    box(0,depth*.5-.02,(high+low-.21)*.5,w+.08,depth+.04,high-low+.21,0x99968f)
    panel(0,.052,mid,w-.03,height,[3,43,234,70])
    box(0,glass-.04,mid,w-.09,.015,height-.025,0x9db2c1,'glass')
    for(const side of [-1,1]){
      const jamb=door+side*.79,span=w*.5-side*jamb
      box(side*(w*.5-.065),glass*.5,mid,.13,glass+.13,height,frame)
      box(jamb,glass,mid,.074,.095,height,frame)
      box(jamb+side*span*.5,glass,high+.14,span,.12,.28,frame)
      const bays=Math.ceil(span/1.67)
      for(let j=1;j<bays;j++)box(jamb+side*span*j/bays,glass,mid,.049,.08,height,frame)
      box(door+side*.09,glass+.06,high+1.04,.032,.039,.56,0xc7cbcb,'steel')
    }
    box(door,glass,mid,.037,.061,height,frame)
    box(0,glass,head-.19,w,.1,.065,frame)
    if(!wide)return
    apron(b,s,land,.86)
    if((seed%4!==0||s.kind==='market')&&height>2.34){
      const overhang=seed%2?1.32:1.05
      const center=new T.Vector3(X(0,.12+overhang/2),head-.13,Z(0,.12+overhang/2))
      const rotation=new T.Quaternion().setFromEuler(new T.Euler(.24,-angle,0,'YXZ'))
      const cloth=seed%3===0?accent:tone
      b.add(shade,'base',new T.Matrix4().compose(center,rotation,new T.Vector3(w+.12,.082,overhang)),cloth)
      box(0,.12+overhang,head-.34,w+.12,.058,.17,cloth)
      box(0,.12+overhang,head-.405,w+.1,.065,.029,0xe9d8ba)
    }else box(0,.48,head-.061,w,.98,.12,frame)
    box(0,.63,head-.25,w*.84,.09,.04,this.mode==='day'?0xb8b8ae:0xffeec5,'light')
  }
  finish(b:Batch){
    this.coffee?.finish(b)
    const count=this.tenants.length
    if(!count)return
    // Upper floors have no interior, so two sets of signs share one cell.
    // Keep the fascia at full resolution even on a dense commercial block.
    const ground=this.tenants.filter(t=>t.front.floor===1).length
    const cells=ground+Math.ceil((count-ground)/2)
    const cols=Math.ceil(Math.sqrt(cells*cellH/cellW))
    const width=cols*cellW,height=Math.ceil(cells/cols)*cellH
    let lower=0,upper=0
    const origins=this.tenants.map(({front})=>{
      const cell=front.floor===1?lower++:ground+upper++*.5
      return [Math.floor(cell%cols)*cellW,(Math.floor(cell/cols)+cell%1)*cellH]
    })
    // Patches are local to each tenant until the tile's final size is known.
    const idx:number[]=[]
    let slot=-1
    for(let i=0;i<this.uv.length;i+=8){
      if(this.tenants[slot+1]?.start===i)slot++
      for(let j=i;j<i+8;j+=2){
        this.uv[j]=(this.uv[j]+origins[slot][0])/width
        this.uv[j+1]=1-(this.uv[j+1]+origins[slot][1])/height
      }
      const k=i/2
      idx.push(k,k+1,k+2,k+1,k+3,k+2)
    }
    const map=canvasMap(width,height,c=>{
      for(const [i,{front}] of this.tenants.entries()){
        c.setTransform(1,0,0,1,origins[i][0],origins[i][1])
        lettering(c,front)
      }
    })
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(this.points,3))
    g.setAttribute('uv',new T.Float32BufferAttribute(this.uv,2))
    g.setIndex(idx);g.computeVertexNormals();g.computeBoundingSphere()
    const mat=new T.MeshStandardMaterial({map,roughness:.56,emissiveMap:map,emissive:0xffffff,
      emissiveIntensity:this.mode==='night'?1.19:this.mode==='dusk'?.73:.2})
    mat.name='Seoul shop signs'
    this.mesh=new T.Mesh(g,mat)
    b.group.add(this.mesh)
    this.tenants=[];this.points=[];this.uv=[]
  }
  dispose(){
    this.coffee?.dispose()
    this.mesh?.geometry.dispose()
    this.mesh?.material.map?.dispose()
    this.mesh?.material.dispose()
  }
}
