import type {Course} from '../course.ts'
import type {Roads} from './road-grade.ts'
import {smoothstep} from '../lines.ts'
import {Vector3} from 'three'
import type {Batch} from './geometry.ts'

// OSM motorway grade separation and filmed crossings along the Gyeongwon
// line. Only promote bridge rows in the immediate track corridor. Neighbouring
// paths, the parallel riverside motorway and level crossings keep their DEM.
export function gyeongwonOverpass(c:Course,r:number[]){
  const line=c.line.code
  if(line!=='Kc'&&line!=='Kd'||!r[5])return false
  const x=(r[0]+r[2])*.5,z=(r[1]+r[3])*.5
  // Wangsimni-ro 392612075/72. The Bundang ramp passes under it as well.
  if(x>5350&&x<5465&&z>835&&z<930)return true
  return line==='Kc'&&(x>-1440&&x< -1380&&z>4730&&z<4820 // Hangang-daero 1507882818/19
    ||ramps.has(r)
    ||x>1380&&x<1450&&z>5050&&z<5180 // Noksapyeong-daero 1091571409/10
    ||x>4410&&x<4620&&z>2160&&z<2260 // Ttukseom-ro 59079366/47
    ||x>5040&&x<5110&&z>1580&&z<1730) // Eungbong bridge 26965302/967697621
}

const ramps=new WeakSet<number[]>()
type Path=Array<[number,number]>
// The road export omits *_link. Reinstate the one-way branches whose
// viaducts cross the tracks in the two Seobinggo approaches. Terminal
// vertices snap to the pre-existing carriageway nodes of seoul-streets.
// OSM coordinates simplified in metres. Width and lift are estimates.
const links:[number,number,Path,boolean?][]=[
  [246253109,2,[[146,5022],[174,5043],[239,5070],[352,5115],[403,5136],
    [421,5146],[432,5160],[440,5178],[456,5257]]],
  [246253100,2,[[753.8,5089.5],[707,5096],[643,5109],[601,5117],[542,5120],
    [490,5117],[480,5120],[470,5126],[462,5136],[459,5146],[456,5257]]],
  [1571298739,3,[[481,5270],[497,5201],[503,5185],[516,5169],[528,5160],
    [554,5151],[675,5137],[703,5131],[814,5104]]],
  [183272556,1,[[2345.5,4325.2],[2277,4384],[2232,4429],[2207,4462],
    [2169,4523],[2044,4775],[2025,4805],[2009,4828],[1962,4879],[1911,4911],[1867,4934],[1828,4973]]],
  [183272645,1,[[1751,5050],[1802,5007],[1948,4932],[1982,4895],[2033,4808],
    [2172,4525],[2211,4465],[2251,4418],[2346,4326]]],
  // At street level the missing links are the drop-off loop and two
  // turns flanking the red diagonal crosswalk on Wangsimni Plaza.
  [247789680,2,[[5290,472],[5288,435],[5292,390],[5290,373.5],[5284,368],
    [5278,369],[5273,369],[5268.3,371.6],[5266.7,376.8],[5267,388],[5268,440],[5268.7,443],[5276,475]],true],
  [247789700,1,[[5281,501],[5280.7,508.5],[5277.6,516.6],[5271,523]],true],
  [188174592,1,[[5264,531],[5275.7,540.3],[5291.2,554.1],[5301,563]],true]
]

// The stacked portion of Seobinggo-ro is squeezed between the embankment
// and the hillside. Aerial imagery shows the upper two-lane road 175357600
// over 921806374 and their flare into Ttukseom-ro 1491915091 / 1395426736.
// Correct the default 17 m width and align both decks with the west bank
// of the simulated Kc pair. Neighbouring chains share their shifted nodes.
function oksuApproach(row:number[]){
  const [x,z,u,v,,,,,,id]=row
  const upper=id===5232||id===1077
  if(!upper&&id!==1250&&id!==3779||x<2500||x>3480||z<2850||z>4200)return
  const shift=(x:number,z:number)=>{
    if(upper){
      const a=5.4*smoothstep(2979,3034,x)+6.248*smoothstep(3260,3363,x)
      const dx=(a+2.31*smoothstep(3363,3385,x))*(1-smoothstep(3385,3449,x))
      return [x-dx,z-dx*.5]
    }
    // Keep the two one-way roads apart in front of Hannam station.
    // The lower one returns under the upper one at its bridge start.
    const separated=smoothstep(2720,2790,x)*(1-smoothstep(2954,2994,x))
    const w=smoothstep(2526,2550,x)*(1-.82*separated),mix=smoothstep(2955,3065,x)
    const dx=(4.4+1.61*mix+1.73*smoothstep(3377,3402,x))*w*(1-smoothstep(3414,3464,x))
    return [x-dx,z-7.7*w*(1-mix)-.5*dx*mix]
  }
  const r=row.slice()
  const from=shift(x,z),to=shift(u,v)
  r[0]=from[0];r[1]=from[1];r[2]=to[0];r[3]=to[1]
  const mid=(x+u)/2
  if(!upper||mid>=3363){
    // Start the two-lane section at the bend by Hannam's east end.
    // Extending the taper one segment further clips the platform buffer.
    const lanes=mid<2745||mid>=3377&&mid<3396?3:mid<3377?2:4
    r[4]=lanes===2?7:lanes===3?10:14
    r[6]=lanes
  }
  return r
}

// Only the riverside roads are also visible from the Line 3 bridge.
export function oksuApproachRoads(roads:Roads){
  const out:Roads={...roads}
  for(let i=10;i<=13;i++)for(let j=11;j<=16;j++){
    const key=i+','+j,source=roads[key]
    if(!source)continue
    const rows=source.map(r=>oksuApproach(r)??r)
    if(rows.some((r,n)=>r!==source[n]))out[key]=rows
  }
  return out
}

export function gyeongwonRoads(roads:Roads){
  const out=oksuApproachRoads(roads)
  // Extend both short Hangang-daero spans to the outside of the skew deck.
  for(const key of ['-6,19','-6,18'])if(roads[key])out[key]=roads[key].map(row=>{
    const [x,z]=row
    if(!(x===-1410&&z===4816||x===-1420&&z===4784))return row
    const end=row.slice()
    end[5]=1
    return end
  })
  // The default two-way widths were assigned to *each* side in the old
  // export. Pull the shoulder away from the rails without detaching joins.
  for(let i=4;i<=18;i++)for(let j=8;j<=21;j++){
    const key=i+','+j,source=out[key]
    if(!source)continue
    const edits=source.map(r=>{
      const [x,z,u,v,w,,,,,chain]=r
      const ttuk=chain===4876&&x>4060&&x<4610&&z>2150&&z<2470
      const seob=chain===2343&&x>1370&&x<2320&&z>4310&&z<5150
      const median=(chain===2343||chain===6764)&&x>=1089&&x<=1405&&z>=5050&&z<=5130
      if(!ttuk&&!seob&&!median)return r
      const row=r.slice()
      if(ttuk){
        const t=(x:number)=>smoothstep(4120,4240,x)*(1-smoothstep(4380,4500,x))
        row[1]=z-4.8*t(x);row[3]=v-4.8*t(u)
        row[4]=Math.min(w,10);row[6]=3
      }else if(median){
        // OSM 544047341 and 218959283 flank the underpass. Leave the
        // sunken lanes visible in the median, especially at their mouth.
        row[4]=10;row[6]=3
      }else if(seob){
        const t=(x:number)=>smoothstep(1540,1770,x)*(1-smoothstep(2110,2280,x))
        row[0]=x-4*t(x);row[1]=z-5.1*t(x)
        row[2]=u-4*t(u);row[3]=v-5.1*t(u)
        row[4]=10;row[6]=3
      }
      return row
    })
    const retained=edits.filter(r=>{
      // The Seobinggo underpass portals are drawn with their ramps below.
      // Omit the level access strips that would cover the sunken pavement.
      if(r[4]!==4)return true
      const [x,z]=r
      return !(x>=1204&&x<=1302&&z>=5184&&z<=5280||
        x===1154&&z===5090||x===1182&&z===5093||x===1209&&z===5096||
        x===1257&&z===5096||x===1217&&z===5091||x===1176&&z===5086)
    })
    if(retained.length!==source.length||retained.some((r,i)=>r!==source[i]))out[key]=retained
  }
  for(const [id,lanes,points,level] of links){
    const width=lanes===3?10:lanes===2?7:4.24
    const bridge=level?0:1,lift=bridge*38
    let chain=0
    let previous:number[]|undefined
    for(let index=1;index<points.length;index++){
      const [ax,az]=points[index-1],[bx,bz]=points[index]
      const length=Math.hypot(bx-ax,bz-az),parts=Math.ceil(length/36)
      for(let i=0;i<parts;i++){
        const x=ax+(bx-ax)*i/parts,z=az+(bz-az)*i/parts
        const u=i+1===parts?bx:ax+(bx-ax)*(i+1)/parts
        const v=i+1===parts?bz:az+(bz-az)*(i+1)/parts
        const key=Math.floor((x+u)/500)+','+Math.floor((z+v)/500)
        const row=[x,z,u,v,width,bridge,lanes,0,bridge,id,Math.round(chain*10),0,0,0,lift,lift]
        // Extend the parapet on the outside at both ends of each bend.
        // The local right vector of a street is (-dz, dx).
        if(previous){
          const dx=x-previous[0],dz=z-previous[1]
          row[12]=previous[13]=Math.round(100*Math.atan2(dz*(u-x)-dx*(v-z),dx*(u-x)+dz*(v-z)))
        }
        previous=row
        if(bridge)ramps.add(row)
        out[key]=[...(out[key]??[]),row]
        chain+=length/parts
      }
    }
  }
  return out
}

// Ichon-ro descends into the two portals of Seobinggo underpass, OSM
// 246253102 and 1571298742. The southern U-turn follows 1571298741.
// Portal positions come from the map. Ramp heights are visual estimates.
const approaches=[
  [1145,5085.4,1257,5098.5,20.01],
  [1204.5,5279.1,1300,5186.2,16.93]
].map(([x,z,u,v,y])=>{
  const length=Math.hypot(u-x,v-z)
  return {x,z,y,length,dx:(u-x)/length,dz:(v-z)/length}
})

// The capped central deck at the north end of Dongjak Bridge is tagged
// construction and access=no (857690348). It shares the splayed abutment
// with 1571298739 and ends above the storage-yard crossing. Its cap and
// physical barricade are visible from above. Never route traffic onto it.
export function dongjakDeck(b:Batch,d:number){
  const y=(z:number)=>z<=5179?28.95:z<=5201?28.95-.94*(z-5179)/22:
    z<5235.5?28.01-1.7*(z-5201)/34.5:26.31-.59*(z-5235.5)/34.5
  const west=(z:number)=>477.55-.0211*(z-5148.43)
  const east=(z:number)=>Math.min(west(z)+11.43,476+(5270-z)*16/69)
  const p=(z:number,x:number,h:number)=>new Vector3(x,y(z)+h,z)
  const section=[5148.43,5158,5179,5191,5201,5214,5221,5235.5,5249,5270]
  for(let i=1;i<section.length;i++){
    const l=section[i-1],r=section[i]
    const a=(t:number,h:number)=>p(l,west(l)+(east(l)-west(l))*t,h)
    const z=(t:number,h:number)=>p(r,west(r)+(east(r)-west(r))*t,h)
    b.quad('base',a(0,0),z(0,0),z(1,0),a(1,0),0x494747,3)
    b.quad('cement',a(0,-.47),a(1,-.47),z(1,-.47),z(0,-.47),0x959186,3)
    for(const t of [0,1]){
      b.quad('cement',a(t,-.49),a(t,0),z(t,0),z(t,-.49),0x88837a,3)
      if(t===1&&l>=5221)continue
      b.rod('cement',a(t,.32),z(t,.32),.34,0xb4b0a6,.36)
      b.rod('steel',a(t,.75),z(t,.75),.052,0x888a88)
      b.rod('steel',a(t,.59),a(t,.79),.053,0x797d7e)
    }
    for(const t of [.12,.4,.62,.88]){
      b.rod('steel',a(t,-1.04),z(t,-1.04),.625,0x345c79,.16)
      b.rod('steel',a(t,-1.68),z(t,-1.68),.069,0x2e4c63,.57)
    }
    if(l>5236)continue
    b.rod('steel',a(.1,-1.07),a(.9,-1.07),.36,0x385d75,.24)
    b.rod('steel',a(.12,-1.59),z(.88,-1.59),.09,0x38708f,.17)
    b.rod('steel',a(.88,-1.59),z(.12,-1.59),.09,0x38708f,.17)
  }
  for(const z of [5149,5187,5222]){
    const x=(west(z)+east(z))*.5,h=y(z)-1.75,w=east(z)-west(z)
    b.block('cement',x,(h+15)/2,z,3.47,h-15,2.08,0x918b7c)
    b.block('cement',x,h-.73,z,w-.65,1.43,2.32,0xada999)
    b.block('steel',x,h-.06,z,w-.96,.19,1.33,0x4f5755)
  }
  const start=section[0]
  b.block('cement',(west(start)+east(start))*.5,y(start)-.37,start,11.74,2.37,.7,0xa49f94)
  for(const where of [5148.04,5235.5]){
    const w=east(where)-west(where)
    b.block('cement',west(where)+w*.5,y(where)+.38,where,w,.82,.46,0xb5ada2)
    for(let i=0;i<14;i++)b.block('paint',west(where)+(i+.5)*w/14,y(where)+.6,where,w/14,.32,.48,i%2?0x3e3d35:0xeeb841)
  }

  // The private crossing feeds a pair of parking aisles to the south
  // (622707265 / 1571979559), omitted by the public street export.
  const h=b.frame(d).y-.59
  for(const [x,z,u,v] of [[469,5202,469,5228],[469,5227,498,5227],[498,5227,524,5217],
    [524,5217,618,5217],[469,5207,618,5206],[618,5206,618,5217],[618,5212,659,5212]]){
    const l=Math.hypot(u-x,v-z),dx=(u-x)/l,dz=(v-z)/l
    const pos=(a:number,t:number,q:number)=>new Vector3(a+q*dz,h+(a-469)*.00188,t-q*dx)
    b.quad('base',pos(x,z,-2.82),pos(u,v,-2.82),pos(u,v,2.82),pos(x,z,2.82),0x5e5f5b,3.1)
  }
}

export function seobinggoRoadCut(nodes:Map<number,{range:number,x:number,y:number,inside:number}>){
  for(const {x,z,y,dx,dz,length} of approaches){
    for(let i=33;i<=43;i++)for(let j=156;j<=167;j++){
      const u=i*32-x,v=j*32-z,t=u*dx+v*dz
      const offset=v*dx-u*dz,range=offset**2+Math.max(-t,t-length,0)**2
      const k=i*65536+j
      if(range>=62**2||range>=(nodes.get(k)?.range??Infinity))continue
      // Both local axes point into the tunnel. Reverse one transverse
      // coordinate so the signed distances agree on the ridge between
      // them. Otherwise interpolation cuts a third slit through the yard.
      nodes.set(k,{range,x:x<1200?offset:-offset,y:y-3,inside:Math.min(t-3,length+13-t)/12})
    }
  }
}

export function seobinggoUnderpass(b:Batch,a:number,z:number){
  const c=b.course,st=c.stations.find(p=>p.stop.code==='K112')
  if(!st)return
  const anchor=st.d+365*c.dir
  if(anchor<a||anchor>=z)return
  for(const {x,z,y,length,dx,dz} of approaches){
    const yaw=Math.atan2(dx,dz)
    const height=(t:number)=>y-(y-14.25)*smoothstep(3,length,t)
    const point=(t:number,q:number,h:number)=>new Vector3(x+dx*t-dz*q,h,z+dz*t+dx*q)
    const block=(key:string,t:number,q:number,h:number,w:number,u:number,l:number,col:number)=>{
      const p=point(t,q,h)
      b.block(key,p.x,h,p.z,w,u,l,col,yaw)
    }
    const cap=(t:number)=>y+.18+(19.89-y-.18)*smoothstep(0,length,t)
    for(let i=0;i<27;i++){
      const l=length*i/27,r=length*(i+1)/27
      const start=height(l),end=height(r),top=cap((l+r)/2)
      const lane=(q:number,w:number,h:number,color:number)=>
        b.quad('base',point(l,q,start+h),point(r,q,end+h),point(r,q+w,end+h),point(l,q+w,start+h),color,2.1)
      lane(-5.13,10.26,0,0x454546)
      block('cement',(l+r)/2,0,Math.min(start,end)-.66,10.74,1.26,r-l+.09,0x77736b)
      lane(-.07,.14,.016,0xedc536)
      for(const s of [-1,1]){
        const q=s*5.11
        lane(s*4.26,.12,.024,0xd8d4c4)
        b.quad('cement',point(l,q,start-.45),point(l,q,top),point(r,q,top),point(r,q,end-.45),0x99958d,2.71)
        block('cement',(l+r)/2,s*5.99,(top+start-1.49)/2,1.91,top-start+1.49,r-l+.02,0x9d9991)
        block('paint',(l+r)/2,s*5.16,top+.21,.32,.32,r-l+.03,0xe7e0d1)
        block('steel',l,s*5.14,top+.65,.065,.88,.065,0x767879)
        block('steel',(l+r)/2,s*5.14,top+1.04,.068,.077,r-l+.03,0x7c8080)
      }
    }
    if(x>1200){
      // The two one-way approaches turn back at a common cul-de-sac
      // below the apartment grounds. Leave the throat free of kerbs.
      block('base',-.92,0,y-.15,10.45,.31,2.23,0x454546)
      for(const q of [-4.7,-3.1,-1.5,0,1.5,3.1,4.7]){
        block('paint',-2.12,q,y+.28,.14,.81,.15,0xb68c21)
        block('paint',-2.12,q,y+.46,.15,.15,.16,0xe4e1d6)
      }
    }
    block('base',length+7,0,14.17,11,.16,14.2,0x383b39)
    block('cement',length+7,0,19.12,14.82,.96,14.8,0x9c978d)
    block('rubber',length+13,0,16.65,11.6,5.56,.7,0x111211)
    for(const s of [-1,1]){
      block('cement',length+7,s*5.84,16.78,1.67,5.82,15.27,0x9c978d)
      for(const d of [2,6,10])block('lamp',length+d,s*3.37,18.63,.12,.11,2.17,0xe4dcc2)
    }
  }
}
