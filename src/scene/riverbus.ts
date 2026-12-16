import * as T from 'three'
import {canvasMap,type LightMode} from './materials.ts'
import {mirrorLayer} from './seoul-facades.ts'
import {jamsilBuoys,piers,riverSailings} from './riverbus-route.ts'

type Point=[number,number,number]
const level=5.7
const hull=0xf0f2f2,white=0xfafaf8,blue=0x133674,seal=0x18222a,glass=0x172738,silver=0xaebac3
const metal=0x677682,board=0x35444d,red=0xda3b2b
const color=new T.Color()

// Merge flat panels with shared materials instead of drawing every post,
// window, sill and handrail separately. X is forward, Z is starboard.
class Panels {
  private xyz:number[]=[]
  private rgb:number[]=[]
  private uv:number[]=[]
  private faces:number[]=[]
  quad(a:Point,b:Point,c:Point,d:Point,col:number,strip=-1){
    const n=this.xyz.length/3
    this.xyz.push(...a,...b,...c,...d)
    this.faces.push(n,n+1,n+2,n,n+2,n+3)
    color.setHex(col)
    for(let i=0;i<4;i++)this.rgb.push(color.r,color.g,color.b)
    if(strip>=0){
      const index=Math.floor(strip),unit=index<20||index>=30?1:1/16
      const left=strip-index+.004,right=strip-index+unit-.004
      const top=1-(index+.025)/32,bottom=1-(index+.975)/32
      this.uv.push(left,bottom,right,bottom,right,top,left,top)
    }
  }
  box(x:number,y:number,z:number,w:number,h:number,l:number,col:number){
    const a=x-w/2,b=x+w/2,u=y-h/2,v=y+h/2,m=z-l/2,n=z+l/2
    this.quad([a,u,n],[b,u,n],[b,v,n],[a,v,n],col)
    this.quad([b,u,m],[a,u,m],[a,v,m],[b,v,m],col)
    this.quad([a,u,m],[a,u,n],[a,v,n],[a,v,m],col)
    this.quad([b,u,n],[b,u,m],[b,v,m],[b,v,n],col)
    this.quad([a,v,n],[b,v,n],[b,v,m],[a,v,m],col)
    this.quad([a,u,m],[b,u,m],[b,u,n],[a,u,n],col)
  }
  side(x:number,y:number,z:number,w:number,h:number,id:number){
    const a=x-Math.sign(z)*w/2,b=2*x-a
    this.quad([a,y-h/2,z],[b,y-h/2,z],[b,y+h/2,z],[a,y+h/2,z],white,id)
  }
  end(x:number,y:number,z:number,w:number,h:number,id:number){
    const a=z+Math.sign(x)*w/2,b=2*z-a
    this.quad([x,y-h/2,a],[x,y-h/2,b],[x,y+h/2,b],[x,y+h/2,a],white,id)
  }
  geometry(){
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(this.xyz,3))
    g.setAttribute('color',new T.Float32BufferAttribute(this.rgb,3))
    if(this.uv.length)g.setAttribute('uv',new T.Float32BufferAttribute(this.uv,2))
    g.setIndex(this.faces)
    g.computeVertexNormals()
    return g
  }
}
type Parts={shell:Panels;lights:Panels;signs:Panels}
const parts=():Parts=>({shell:new Panels(),lights:new Panels(),signs:new Panels()})

// Both identification boards and the advertising strips share a single
// atlas. The billboards are original river graphics, not captured ads.
function lettering(){
  return canvasMap(1024,2048,p=>{
    p.scale(1,.5)
    const row=(i:number,bg:string,ink:string,s:string,size=82)=>{
      p.fillStyle=bg;p.fillRect(0,i*128,1024,128)
      p.fillStyle=ink;p.font='bold '+size+'px "Apple SD Gothic Neo",sans-serif'
      p.textAlign='center';p.textBaseline='middle';p.fillText(s,512,i*128+67,985)
    }
    piers.forEach((p,i)=>row(i,'#394550','#fff',p.name+'  '+p.latin))
    row(8,'#0000','#0a367a','Hangang Bus',114)
    row(9,'#16336d','#ffffff','Hangang Bus')
    row(10,'#16336d','#ffffff','한강버스     HANGANG BUS',80)
    row(11,'#362658','#d3fe7c','Nice to   CU',102)
    const sky=p.createLinearGradient(0,12*128,0,13*128)
    sky.addColorStop(0,'#1168aa');sky.addColorStop(.72,'#efabaa');sky.addColorStop(1,'#4284af')
    p.fillStyle=sky;p.fillRect(0,12*128,1024,128)
    for(let i=0;i<40;i++){
      const h=17+(i*83)%37
      p.fillStyle=i%3?'#365d82':'#5285a6'
      p.fillRect(i*26,13*128-h,25,h)
    }
    p.fillStyle='#fff';p.fillText('한강에서 만나는 서울',512,12*128+57,950)
    row(13,'#283742','#ffe9c4','bb.q CHICKEN',88)
    row(14,'#234c39','#fff','STARBUCKS',98)
    row(15,'#342821','#fff','TERAROSA',98)
    row(16,'#2d3848','#fff','Vinyl.',108)
    row(17,'#303438','#fff','BITE & REST',94)
    row(18,'#283242','#ffdfbe','Newcase',95)
    row(19,'#394550','#fff','여객 대기실',84)
    // Interior depth behind the dark glass. The 16 neighbouring panes
    // in each strip share a horizon, bright ceiling and reflected sky.
    for(let i=20;i<30;i++){
      const y=i*128,cabin=i>=28
      const sky=p.createLinearGradient(0,y,0,y+128)
      sky.addColorStop(0,cabin?'#182730':'#1c222a')
      sky.addColorStop(.28,cabin?'#304454':i%2?'#998d7e':'#788085')
      sky.addColorStop(.72,cabin?'#213748':'#444e50')
      sky.addColorStop(1,cabin?'#172c3b':'#6d7171')
      p.fillStyle=sky;p.fillRect(0,y,1024,128)
      for(let x=0;x<1024;x+=64){
        const k=x/64+i
        if(!cabin){
          p.fillStyle='#fff3d4';p.fillRect(x+6,y+21+k%3*4,44,5)
          p.fillStyle='#102332';p.fillRect(x+15,y+27,4,76)
          if(k%5===1||k%7===3){
            p.fillStyle=['#edb386','#ffe2d2','#a8ddff'][k%3];p.fillRect(x+20,y+34,34,41)
            p.fillStyle='#fff8e8';p.fillRect(x+24,y+39,25,5)
          }else if(k%3){
            const lit=p.createLinearGradient(x,y+17,x,y+107)
            lit.addColorStop(0,'#fff1cdcf');lit.addColorStop(.55,'#ffce847a');lit.addColorStop(1,'#4e464291')
            p.fillStyle=lit;p.fillRect(x+21,y+16,40,85)
          }
          p.fillStyle='#282d30';p.fillRect(x+2,y+82,60,7)
          p.fillRect(x+16,y+85,6,31);p.fillRect(x+50,y+85,4,31)
        }
        p.fillStyle=k%4?(cabin?'#10243188':'#10243155'):'#0b1a27bc';p.fillRect(x,y,64,128)
        if(k%3===2){
          p.fillStyle='#151e2abb';p.fillRect(x+26,y+57,16,40)
          p.beginPath();p.arc(x+34,y+50,8,0,2*Math.PI);p.fill()
        }
        p.fillStyle='#c3d9e02c';p.fillRect(x+4,y+4,k%3+1,118)
        p.fillStyle='#c7dde62e';p.fillRect(x,y+103,64,3)
      }
    }
    for(const id of [30,31]){
      p.save();p.translate(id===30?0:1024,id*128);p.scale(id===30?1:-1,1)
      p.fillStyle='#edf1f4';p.fillRect(0,0,1024,128)
      for(let x=-240;x<=1024;x+=29){
        p.strokeStyle='#144586';p.lineWidth=21-17*x/1024
        p.beginPath();p.moveTo(x,128);p.lineTo(x+240,0);p.stroke()
      }
      p.restore()
    }
  })
}

// Hull, foredeck and cycle racks: https://mediahub.seoul.go.kr/archives/2013587
// Boarding rail and pier photographs: https://mediahub.seoul.go.kr/archives/2017458
const gateX=-12.58
function ship(){
  const out=parts(),{shell:b,lights,signs}=out
  const navy=0x102f61
  // Twin narrow hulls, a broad flat bridge deck and a swept passenger roof.
  for(const s of [-1,1]){
    const skin=[[ -17.5,4.72,1.78],[-11.3,4.72,1.78],[-7.8,4.72,1.78],[10,4.72,1.78],[14,4.57,1.92],[17.5,4.1,2.22]]
    for(let i=1;i<skin.length;i++){
      const [u,w,inside]=skin[i-1],[v,r,next]=skin[i]
      const col=i===1?blue:i===2?0x5374ae:hull
      b.quad([u,-.54,s*w],[v,-.54,s*r],[v,1.72,s*r],[u,1.72,s*w],col)
      b.quad([v,-.54,s*next],[u,-.54,s*inside],[u,1.72,s*inside],[v,1.72,s*next],navy)
      b.quad([u,1.72,0],[v,1.72,0],[v,1.72,s*r],[u,1.72,s*w],blue)
      b.quad([u,1.51,s*(w+.022)],[v,1.51,s*(r+.022)],[v,1.69,s*(r+.022)],[u,1.69,s*(w+.022)],seal)
      b.quad([u,.01,s*(w+.01)],[v,.01,s*(r+.01)],[v,.19,s*(r+.01)],[u,.19,s*(w+.01)],navy)
      // Sweep the waterline stripe up the two tapered bows.
      if(u>=10){
        const a=.19+(u-10)*.12,d=.19+(v-10)*.12
        b.quad([u,a,s*(w+.025)],[v,d,s*(r+.025)],[v,d+.26,s*(r+.025)],[u,a+.26,s*(w+.025)],blue)
      }
    }
    for(const [x,w,inner] of [skin[0],skin[5]]){
      b.quad([x,-.54,s*inner],[x,-.54,s*w],[x,1.72,s*w],[x,1.72,s*inner],x<0?blue:hull)
    }
    b.box(-2.2,2.82,s*4.45,19.6,1.66,.09,glass)
    b.quad([7.6,1.99,s*4.5],[10.1,1.99,s*4.5],[7.5,3.65,s*4.5],[6.8,3.65,s*4.5],glass)
    b.quad([-13.5,1.73,s*4.51],[-11.8,1.73,s*4.51],[-11.1,3.72,s*4.51],[-13.5,3.72,s*4.51],blue)
    for(let i=0;i<12;i++){
      const x=-10.94+i*1.56
      signs.side(x,2.82,s*4.515,1.47,1.42,28+i/16)
      b.box(x+.765,2.78,s*4.54,.05,1.57,.045,seal)
    }
    signs.side(-9.55,.86,s*4.744,3.52,1.3,s>0?30:31)
    signs.side(1,.86,s*4.743,8.7,1.15,8)
    signs.side(-14.52,1.01,s*4.745,5.24,.65,9)
    signs.end(-17.516,1.46,s*3.11,2.73,.48,s>0?9:10)
    signs.side(10.61,3.27,s*4.46,2.14,.44,10)
    b.box(gateX,2.69,4.535*s,1.62,1.92,.075,seal)
    for(const q of [-1,1]){
      signs.side(gateX+.39*q,2.93,s*4.59,.69,1.16,29+(q+1)/16)
      b.box(gateX+.86*q,2.69,4.57*s,.086,1.94,.095,silver)
      b.box(gateX+.86*q,2.18,4.71*s,.067,.91,.07,white)
    }
    b.box(gateX,3.68,4.57*s,1.82,.12,.095,hull)
    // Fore and aft safety rails and mooring points.
    for(const [x,l,z] of [[-15.45,3.87,4.53],[14.71,5.21,4.05]]){
      const trim=x<0?blue:hull
      for(let i=0;i<=4;i++)b.box(x+l*(i/4-.5),2.19,s*z,.06,.94,.06,trim)
      for(const y of [2.08,2.62])b.box(x,y,s*z,l,.065,.065,trim)
      b.box(x,1.92,s*(z-.28),.32,.42,.32,seal)
    }
    for(const x of [-17.38,17.36]){
      b.box(x,2.24,2*s,.07,1.04,.07,x<0?blue:hull)
      for(const y of [2.12,2.72])b.box(x,y,2*s,.07,.064,4,x<0?blue:hull)
    }
    // The open stern has blue coamings, orange rings and cycle stands.
    b.box(-17.41,1.94,2.19*s,.16,.47,4.36,blue)
    b.box(-15.86,1.94,s*4.62,3.12,.47,.14,blue)
    for(let i=0;i<4;i++){
      const z=(.5+i*.88)*s
      for(const q of [-.11,.11]){
        b.box(-16.51,1.93,z+q,.05,.39,.05,silver)
        b.box(-17.11,1.96,z+q,.05,.48,.05,silver)
        b.box(-16.81,2.15,z+q,.65,.046,.047,silver)
      }
    }
    b.box(15.9,1.91,s*4.04,2.99,.39,.19,hull)
    b.box(17.39,1.9,s*2.47,.15,.44,3.26,hull)
    lights.box(12.15,4.03,3.83*s,.23,.135,.17,s<0?0xff3425:0x56ff9f)
    for(let i=0;i<18;i++){
      const a=i*Math.PI/9
      b.box(-14.04+.36*Math.cos(a),2.48+.36*Math.sin(a),s*4.58,.14,.14,.095,i%5?0xeb5c2b:white)
    }
  }
  for(const x of [-17.18,17.46])for(let i=0;i<16;i++){
    const a=i*Math.PI/8
    b.box(x,2.18+.34*Math.cos(a),.34*Math.sin(a),.08,.14,.14,i%4?0xf05f25:hull)
  }
  b.box(17.41,1.37,0,.15,.6,4.43,hull)
  b.box(-.08,1.45,0,34.84,.45,4.48,navy)
  b.box(-.8,2.76,0,25.3,2.08,8.86,hull)
  b.box(-.28,3.82,0,28.58,.26,8.96,hull)
  b.box(-9.46,3.85,0,12.06,.25,8.63,0x3c68ad)
  for(let j=0;j<9;j++){
    const x=-6.6+j*.92
    b.box(x,3.954,0,.92,.052,8.61,
      [0x4773b3,0x5981b9,0x698fbf,0x7c9dc6,0x8eaccf,0xa5bad9,0xbacbe2,0xcbd8e9,0xe3e9f1][j])
  }
  b.box(11.89,2.65,0,.12,1.47,7.56,glass)
  // Reuse the cabin atlas for the forward windows, leaving dark mullions.
  for(let i=-3;i<=3;i++)signs.end(11.98,2.65,i*1.06,.98,1.3,29+(i+8)/16)
  b.box(-13.5,2.71,0,.17,1.66,6.9,navy)
  for(const s of [-1,1]){
    b.quad([14,3.96,s*4.48],[15.37,3.96,s*2.62],[15.37,3.96,0],[14,3.96,0],hull)
    b.quad([14,3.96,s*4.48],[15.37,3.96,s*2.62],[15.37,3.69,s*2.62],[14,3.69,s*4.48],hull)
    for(let j=0;j<18;j++)b.box(-13.1+j*1.05,3.98,s*2.96,.043,.048,2.39,0x8392a3)
    b.box(-7.55,4.06,s*1.76,10.4,.15,.12,0xb9c6d1)
    for(const x of [-10.66,-7.51,-4.85]){
      b.box(x,4.01,s*1.03,1.73,.12,1.36,0x273f6d)
      b.box(x,4.09,s*1.03,1.53,.061,1.18,0x264c80)
      // Flush cell seams on the roof panels, visible from the bridges.
      const z=s*1.03
      for(const dx of [-.38,0,.38]){
        b.quad([x+dx-.015,4.13,z-.59],[x+dx+.015,4.13,z-.59],
          [x+dx+.015,4.13,z+.59],[x+dx-.015,4.13,z+.59],silver)
      }
      b.quad([x-.765,4.13,z-.015],[x+.765,4.13,z-.015],[x+.765,4.13,z+.015],[x-.765,4.13,z+.015],silver)
    }
    b.box(10.48,4.02,s*1.63,.58,.14,.49,metal)
    b.box(10.48,4.17,s*1.63,.66,.16,.51,hull)
    b.box(4,4.65,s*2.39,2.52,1.05,.053,glass)
    b.quad([-4.51,4,s*2.42],[-3.06,4,s*2.42],[.33,5.32,s*2.42],[-1.81,5.32,s*2.42],red)
    for(const x of [2,3.45])b.box(x,4.79,s*2.455,.94,.79,.069,silver)
    b.quad([5.16,4,s*2.39],[7.56,4,s*1.63],[8.14,5.29,s*1.76],[5.16,5.29,s*2.39],glass)
  }
  b.box(15.37,3.825,0,.05,.27,5.23,hull)
  b.box(1.55,4.65,0,7.11,1.37,4.72,hull)
  b.quad([-4.5,4,-2.42],[-4.5,4,2.42],[-1.81,5.32,2.42],[-1.81,5.32,-2.42],hull)
  for(const z of [-.64,.64]){
    b.box(-4.86,4.54,z,1.21,.95,1.22,0xe55d24)
    b.box(-4.86,5.03,z,1.25,.08,1.25,0xff8b44)
    for(const x of [-5.25,-4.44])b.box(x,4.54,z,.053,1.09,1.26,silver)
  }
  b.box(-1.77,5.35,0,1.05,.18,4.9,hull)
  b.box(3.04,5.36,0,10.38,.19,4.99,white)
  b.quad([7.56,4,-1.63],[7.56,4,1.63],[8.14,5.29,1.76],[8.14,5.29,-1.76],glass)
  for(const z of [-.65,.65]){
    b.quad([7.55,4,z-.05],[7.55,4,z+.05],[8.14,5.29,z+.05],[8.14,5.29,z-.05],silver)
  }
  b.box(5.09,5.65,0,.44,.51,.36,metal)
  for(let i=0;i<3;i++)b.box(.31+i*1.3,5.52,.075,.46,.115,.74,0xa3adb3)
  b.box(2.86,5.64,1.62,.27,.37,.26,metal)
  b.box(2.86,5.86,1.62,.34,.19,.36,white)
  b.box(5.09,5.98,0,.29,.15,1.69,hull)
  b.box(1.93,5.86,0,.086,.94,.086,silver)
  lights.box(1.93,6.37,0,.17,.11,.17,0xffede7)
  return out
}

// The level difference between the catamaran's aft gate and the
// floating platform is constant. Mirror this short bridge at the berth.
function boardingBridge(){
  const b=new Panels()
  b.box(gateX,1.41,6.75,1.64,.09,.43,silver)
  for(const [y,surface] of [[1.78,silver],[1.68,board]]){
    b.quad([gateX-.81,y,4.53],[gateX-.81,y-.29,6.86],
      [gateX+.81,y-.29,6.86],[gateX+.81,y,4.53],surface)
  }
  for(const s of [-1,1]){
    const x=gateX+s*.79
    for(const y of [1.75,2.21,2.68]){
      b.quad([x,y,4.56],[x,y-.29,6.86],[x,y-.22,6.86],[x,y+.07,4.56],silver)
    }
    for(let i=0;i<3;i++)b.box(x,2.23-.145*i,4.58+1.13*i,.07,1,.07,white)
  }
  return b.geometry()
}

// Replace exactly the eight generic map footprints. Two come from
// seoul-streets.bin's horizon, the others from seoul-buildings.bin.
export function riverBusFootprint(x:number,z:number){
  return x===-11850&&z===-1002||x===-7366&&z===1268||x===-3846&&z===4116||
    x===3400&&z===4364||x===3533&&z===3019||x===5563&&z===3123||
    x===7821&&z===4126||x===9439&&z===5242
}

// Trussed shore gangways follow the operator's pontoons and OSM path
// endpoints. Work in the pontoon frame to keep both landings connected.
function gangway(b:Panels,id:number,landing:Point){
  const p=piers[id],c=Math.cos(p.angle),s=Math.sin(p.angle)
  const [x,h,z]=landing,dx=x-p.x,dz=z-p.z
  const end=dx*c+dz*s,back=-dx*s+dz*c
  const start=Math.min(p.width/2-4,Math.max(4-p.width/2,end))
  const span=back+p.depth/2
  const length=Math.hypot(end-start,span)
  // At Oksu the cycle path continues under the expressway. Only
  // the riverside 24 m of the ramp descends towards the pontoon.
  const breakAt=id===4?24/length:1
  const point=(t:number,y:number,r:number):Point=>[
    start+t*(end-start)-r*span/length,
    1.44+Math.min(1,t/breakAt)*(h-level-1.44)+y,
    -p.depth/2+t*span+r*(end-start)/length
  ]
  const panel=(a:number,d:number,r:number,from:number,to:number,size:number)=>{
    b.quad(point(a,from,r),point(d,to,r),point(d,to+size,r),point(a,from+size,r),silver)
  }
  const spans=breakAt<1?[[0,breakAt],[breakAt,1]]:[[0,1]]
  for(const [a,d] of spans){
    b.quad(point(a,0,-1.47),point(a,0,1.47),point(d,0,1.47),point(d,0,-1.47),0x9aa3a8)
    b.quad(point(a,-.32,-1.47),point(a,-.32,1.47),point(d,-.32,1.47),point(d,-.32,-1.47),board)
  }
  // Galvanised tread plates with a transverse seam at each joint.
  for(let i=0;i<length;i++){
    const t=i/length,d=(i+.036)/length
    b.quad(point(t,.014,-1.43),point(t,.014,1.43),point(d,.014,1.43),point(d,.014,-1.43),0x4d5b68)
  }
  const n=Math.max(6,Math.round(length/2))
  for(const side of [-1,1]){
    const q=side*1.46
    for(const [a,d] of spans){
      panel(a,d,q,-.37,-.37,.48)
      panel(a,d,q,1.18,1.18,.15)
      for(const y of [.3,.58,.86])panel(a,d,q,y,y,.028)
      for(const v of [.84,1.33]){
        const r=side*v,k=side*(v+.039)
        b.quad(point(a,.009,r),point(a,.009,k),point(d,.009,k),point(d,.009,r),0x64757e)
      }
    }
    for(let i=0;i<n;i++){
      const a=i/n,d=(i+1)/n
      panel(a,d,q,i%2?1.21:0,i%2?0:1.21,.16)
      if(i%3===0){
        const [x,y,z]=point(a,0,q)
        b.box(x,y+.65,z,.12,1.36,.12,silver)
      }
    }
    for(let i=1;i<length/19;i++){
      const [x,y,z]=point(i*19/length,0,q*.76)
      b.box(x,y/2-.3,z,.46,y+.6,.46,board)
    }
    const [x,y,z]=point(1,0,q*.8)
    b.box(x,y-1.5,z,.5,3,.5,0x9d9c96)
  }
}

// Operator photos show two low, illuminated pavilions, the smaller
// Seoul Forest float and five glazed three-tier terminals with roof LEDs.
// https://hgbus.co.kr/itc/information/wharf?menuId=24
function terminal(id:number){
  const out=parts(),{shell:b,lights,signs}=out
  const p=piers[id],low=p.levels===1,forest=id===5
  const w=p.width,l=p.depth,h=p.levels*3.72+1.46
  b.box(0,.4,0,w,2,l,forest?0x1972b7:low?0xc9cdd0:metal)
  b.box(0,1.36,0,w+.12,.19,l+.06,board)
  b.box(0,.04,0,w+.08,.38,l+.08,low?0x435052:0x9b4232)
  b.box(0,1.26,0,w+.23,.097,l+.18,silver)
  for(const side of [-1,1]){
    for(let i=0,n=Math.ceil(w/3.8);i<=n;i++){
      const x=(i/n-.5)*(w-.92)
      b.box(x,.67,side*l/2,.48,1.61,.29,seal)
      b.box(x,.91,side*(l/2+.15),.24,.095,.01,0x90928b)
      b.box(x+.55,.74,side*(l/2+.045),.045,1.03,.025,0x5c6465)
      if(i%3===0&&(side<0||Math.abs(Math.abs(x)+gateX)>1.8))
        b.box(x,1.67,side*(l/2-.49),.42,.46,.49,metal)
    }
    for(let i=0;i<=6;i++)b.box(side*(w/2-.26),2.03,(i/6-.5)*l,.09,1.12,.09,silver)
    for(const y of [1.84,2.44])b.box(side*(w/2-.26),y,0,.075,.073,l,silver)
  }
  const body=w-(low?7:4),depth=l-3.6
  const accents=[[0xffdaa7],[0x8eb4ff,0xffdfa0,0xd9aeff],[0xffbf93,0xbdc5ff,0xfff3ab],
    [0x80e3aa,0x86e3a8,0x87ffd3],[0xffdfae],[0xffdfa4],[0xffbd8e,0xffc79c,0xffc89a],
    [0x9baaff,0x95e59c,0xffae9f]]
  for(let j=0;j<p.levels;j++){
    const y=1.46+j*3.72,col=accents[id][j]
    b.box(0,y+1.69,0,body,3.46,depth,forest?hull:board)
    b.box(0,y+3.54,0,body+1.84,.39,depth+1.77,hull)
    lights.box(0,y+3.48,0,body+1.91,.185,depth+1.81,col)
    b.box(0,y+3.29,0,body+1.91,.097,depth+1.85,silver)
    for(const s of [-1,1]){
      const count=Math.floor(body/1.97)
      for(let u=0;u<5;u++){
        b.box(s*(body/2+.023),y+.35+.67*u,0,.067,.032,depth,seal)
      }
      for(let k=0;k<3;k++)signs.end(s*(body/2+.08),y+1.68,(k-1)*1.23,1.13,2.8,22+(k+id)%16/16)
      if(j===0)for(let k=0;k<5;k++){
        lights.box(body*(k-2)*.18,y+3.23,s*(depth/2+.5),1.9,.14,.12,0xffd4a1)
      }
      for(let k=0;k<count;k++){
        const x=((k+.5)/count-.5)*body
        if(forest&&Math.abs(x)>2&&k%3)continue
        const z=s*(depth*.5+.05)
        const shade=(k+j*3+id)%7
        signs.side(x,y+1.67,z,body/count-.13,2.88,20+(j*2+id)%8+(k%16)/16)
        if(shade%3===0)b.box(x,y+.6,z+s*.079,body/count-.12,.48,.07,board)
        if(j===0&&k%9===3)lights.box(x,y+1.7,z+s*.09,1.13,2.07,.05,k%2?0xe4968b:0x65abcc)
      }
      b.box(0,y+2.55,s*(depth/2+.125),body,.103,.116,board)
      // Separate arrival and departure gates face the water. Either
      // can receive the aft boarding bridge depending on vessel heading.
      if(!j&&s>0)for(const gate of [gateX,-gateX]){
        const edge=depth/2+.31
        b.box(gate,y+1.39,edge,2.12,2.77,.094,seal)
        for(let m=0;m<9;m++)
          b.box(gate+(m-4)*.23,y+2.77,edge+.08,.23,.18,.068,m%2?seal:0xeab937)
        for(const q of [-1,1]){
          b.box(gate+q*1.08,y+1.44,edge+.11,.12,2.91,.13,silver)
          b.box(gate+q*.99,y+.61,l/2-.78,.08,1.18,.08,silver)
          for(const h of [y+.63,y+1.18])b.box(gate+q*.99,h,l/2-.84,.07,.07,1.36,silver)
        }
      }
      if(forest){
        signs.side(0,3.8,s*(depth/2+.18),6.46,.68,19)
      }else if(j||s<0){
        b.box((body*.5-3)*s,y+1.7,s*(depth/2+.14),5.83,3.27,.14,board)
        signs.side((body*.5-3)*s,y+1.92,s*(depth/2+.228),4.61,.74,
          !j?11:j===1?13:([0,18,14,17,0,0,16,15][id]))
      }
    }
  }
  for(const s of [-1,1]){
    for(let i=0,n=Math.ceil(body/2.5);i<=n;i++)b.box(body*(i/n-.5),h+.54,s*depth/2,.075,1.12,.075,silver)
    lights.box(0,h+1.09,s*depth/2,body,.069,.085,0xffe1b5)
    b.box(0,h+.53,s*depth/2,body,.06,.055,silver)
    if(low){
      b.box(0,h+1.81,s*depth*.3,body*.49,.12,.14,white)
      for(let i=-2;i<=2;i++)b.box(body*i*.12,h+.9,s*depth*.3,.13,1.84,.13,white)
    }
    const x=low?s*(body*.5-6.4):6.4-body*.5
    b.box(x,h+.56,s*(depth/2+.86),11.41,1.37,.18,board)
    signs.side(x,h+.56,s*(depth/2+.96),11.3,1.31,id)
    if(low&&!forest){
      b.box(-x,h+.56,s*(depth/2+.86),5.16,1.17,.18,board)
      signs.side(-x,h+.56,s*(depth/2+.96),5.08,1.12,11)
    }
  }
  if(!low){
    const x=7.05-body/2
    // Roof deck, stair core and screened mechanical plant.
    b.box(body*.24,h+1.11,0,5.56,2.28,depth*.35,board)
    for(const side of [-1,1]){
      const left=body*.24-3,right=left+6,edge=side*depth*.195
      b.quad([left,h+2.27,edge],[right,h+2.27,edge],[right,h+3.18,0],[left,h+3.18,0],hull)
      for(const x of [left+.22,right-.22])
        b.quad([x,h+2.25,edge],[x,h+2.25,0],[x,h+3.18,0],[x,h+2.27,edge],glass)
      for(let i=0;i<4;i++)b.box(body*.24,h+.63+i*.36,side*(depth*.175+.06),4.94,.12,.12,metal)
      b.box(body*.07,h+.43,side*depth*.34,3.8,.76,.74,0xa79b88)
      b.box(body*.07,h+.86,side*depth*.34,3.6,.35,.66,0x576648)
    }
    b.box(x,h+.82,0,9.76,1.61,depth*.66,seal)
    b.box(x,h+4.12,0,13.63,5.13,depth*.91,seal)
    for(const s of [-1,1]){
      const z=s*(depth*.455+.031)
      signs.side(x,h+4.73,z,13.42,2.74,12)
      const end=x+s*6.855
      const far=(y:number,w:number,id:number)=>{
        const half=s*depth*.449
        signs.quad([end,y-w/2,half],[end,y-w/2,-half],[end,y+w/2,-half],[end,y+w/2,half],white,id)
      }
      far(h+4.73,2.74,12)
      far(h+2.51,1.52,10)
      signs.side(x,h+2.51,z,13.42,1.52,10)
      for(let k=0;k<8;k++)lights.box(x-6.72+1.91*k,h+3.43,z+s*.022,.05,3.28,.031,0x8fcbe5)
    }
  }
  for(const landing of p.lands)gangway(b,id,landing)
  return out
}

function wake(){
  const g=new T.PlaneGeometry(1,1).rotateX(-Math.PI/2).rotateY(-Math.PI/2).translate(-.5,0,0)
  const map=canvasMap(256,256,p=>{
    let seed=905
    const random=()=>((seed=seed*16807%2147483647)/2147483647)
    for(let i=0;i<5000;i++){
      const t=random(),s=random()<.5?-1:1
      const centre=128+s*(35+t*62)
      const x=centre+(random()-.5)*(32+67*t)
      p.fillStyle='rgba(232,248,251,'+(.31*(1-t))+')'
      p.fillRect(x,t*256,1+random()*6,1+random()*4)
    }
  })
  return new T.Mesh(g,new T.MeshBasicMaterial({map,transparent:true,opacity:.68,depthWrite:false}))
}

// Static floats share a mesh. One soft point per lamp keeps them
// legible in the distant night view without lighting the entire river.
function channelLights(material:T.Material){
  const b=new Panels(),coords:number[]=[]
  for(const [x,z,col] of jamsilBuoys){
    const point=(i:number,y:number,r:number):Point=>[x+r*Math.cos(i*Math.PI/5),level+y,z+r*Math.sin(i*Math.PI/5)]
    for(const [a,d,r,u] of [[-.38,.64,1.02,1.02],[.64,.79,1.02,.46],[.79,1.51,.46,.29],[2.46,2.65,.36,.36]]){
      for(let i=0;i<10;i++)b.quad(point(i,a,r),point(i,d,u),point(i+1,d,u),point(i+1,a,r),col)
    }
    for(const i of [0,3,5,8]){
      const [x,y,z]=point(i,2,.234)
      b.box(x,y,z,.082,1.16,.082,col)
    }
    b.box(x,level+2.76,z,.24,.23,.24,white)
    coords.push(x,level+2.85,z)
  }
  const mesh=new T.Mesh(b.geometry(),material)
  const map=canvasMap(64,64,p=>{
    const glow=p.createRadialGradient(32,32,0,32,32,32)
    glow.addColorStop(0,'#fff');glow.addColorStop(.25,'#ffffff9a');glow.addColorStop(1,'#ffffff00')
    p.fillStyle=glow;p.fillRect(0,0,64,64)
  })
  const points=new T.BufferGeometry()
  points.setAttribute('position',new T.Float32BufferAttribute(coords,3))
  const colors=new T.Float32BufferAttribute(new Float32Array(coords.length),3)
  points.setAttribute('color',colors)
  const lamps=new T.Points(points,new T.PointsMaterial({map,vertexColors:true,transparent:true,depthWrite:false,
    blending:T.AdditiveBlending,sizeAttenuation:false,size:9}))
  mesh.add(lamps)
  mesh.layers.enable(mirrorLayer)
  lamps.layers.enable(mirrorLayer)
  return {mesh,lamps,colors}
}

export class RiverBus {
  private root=new T.Group()
  private terminals:T.Group[]=[]
  private boats:T.Group[]=[]
  private shell=new T.MeshLambertMaterial({vertexColors:true,side:T.DoubleSide})
  private lights=new T.MeshBasicMaterial({vertexColors:true})
  private signs=new T.MeshBasicMaterial({vertexColors:true,alphaTest:.4})
  private spray?:ReturnType<typeof wake>
  private channel?:ReturnType<typeof channelLights>
  private geometry:T.BufferGeometry[]=[]
  constructor(scene:T.Scene){
    this.root.name='한강버스'
    scene.add(this.root)
  }
  private model(parts:Parts){
    this.signs.map??=lettering()
    const group=new T.Group()
    for(const key of ['shell','lights','signs'] as const){
      const geometry=parts[key].geometry()
      this.geometry.push(geometry)
      const mesh=new T.Mesh(geometry,this[key])
      mesh.layers.enable(mirrorLayer)
      group.add(mesh)
    }
    this.root.add(group)
    return group
  }
  update(eye:T.Vector3,clock:number,mode:LightMode,low:boolean){
    const {x,y,z}=eye
    this.root.visible=y>2&&x>-14800&&x<12600&&z>-4100&&z<9880
    if(!this.root.visible)return
    this.lights.color.setScalar(mode==='night'?1.45:mode==='dusk'?1.2:.86)
    this.signs.color.setScalar(mode==='night'?1.42:1)
    const range=low?2100:3200
    for(const [id,p] of piers.entries()){
      const active=(x-p.x)**2+(z-p.z)**2<range**2
      if(!active&&!this.terminals[id])continue
      const station=this.terminals[id]??=this.model(terminal(id))
      station.name=p.name+' 선착장'
      station.position.set(p.x,level,p.z)
      station.rotation.y=-p.angle
      station.visible=active
    }
    if(this.terminals[7]?.visible){
      if(!this.channel){
        this.channel=channelLights(this.shell)
        this.geometry.push(this.channel.mesh.geometry,this.channel.lamps.geometry)
        this.root.add(this.channel.mesh)
      }
      const {mesh,lamps,colors}=this.channel
      mesh.visible=true
      lamps.visible=mode!=='day'&&(x-9330)**2+(z-5120)**2<1750**2
      if(lamps.visible){
        jamsilBuoys.forEach((b,i)=>{
          const pulse=Math.sin(clock*(1.9+i*.09)+i)**4
          color.setHex(b[2]).multiplyScalar(.57+3*pulse)
          colors.setXYZ(i,color.r,color.g,color.b)
        })
        colors.needsUpdate=true
      }
    }else if(this.channel)this.channel.mesh.visible=false
    let count=0
    for(const run of riverSailings(clock)){
      if((x-run.x)**2+(z-run.z)**2>range**2)continue
      if(!this.boats[count]){
        const group=count?this.boats[0].clone():this.model(ship())
        if(count)this.root.add(group)
        else{
          const bridge=new T.Mesh(boardingBridge(),this.shell)
          this.geometry.push(bridge.geometry)
          bridge.layers.enable(mirrorLayer)
          group.add(this.spray=wake(),bridge)
        }
        this.boats.push(group)
      }
      const boat=this.boats[count++]
      boat.name='한강버스 '+(run.line*8+run.trip+1)
      boat.position.set(run.x,level,run.z)
      boat.rotation.y=-run.heading
      boat.visible=true
      const [,,,foam,bridge]=boat.children
      foam.visible=!low&&run.speed>.35
      foam.position.set(-17.45,.083,0)
      foam.scale.set(7.3*run.speed,1,20)
      bridge.visible=run.boarding>.01
      if(bridge.visible&&run.at!==undefined){
        const side=-Math.sign(Math.cos(run.heading-piers[run.at].angle))
        bridge.scale.z=side*run.boarding
        bridge.position.z=4.53*side*(1-run.boarding)
      }
    }
    this.spray?.material.color.setScalar(mode==='night'?.135:mode==='dusk'?.64:1)
    for(let i=count;i<this.boats.length;i++)this.boats[i].visible=false
  }
  dispose(){
    this.root.removeFromParent()
    for(const geometry of this.geometry)geometry.dispose()
    this.shell.dispose()
    this.lights.dispose()
    this.signs.map?.dispose()
    this.signs.dispose()
    this.spray?.material.map?.dispose()
    this.spray?.material.dispose()
    this.spray?.geometry.dispose()
    this.channel?.lamps.material.map?.dispose()
    this.channel?.lamps.material.dispose()
  }
}
