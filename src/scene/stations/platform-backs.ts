import type {Course,Platform} from '../../course.ts'
import {HALF,type Batch,type ProfilePoint} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {openPaving} from '../platform-finish.ts'

// Rear edges of the Gyeongbu and Janghang side platforms, where photographs
// show a wall instead of the plain rail. Heights are read against a 1.96 m
// name board and the 2.1 m doors, colours from the same photographs. `x` is
// the outer edge and `s` points away from the track.
type Paned={dado:number;mid:number;top:number;colour:number;joints?:number;frame:number;post:number;bay:number;panes:number}
const paned:Record<string,Paned>={
  // Osan College (#20506, #993, #33455): white tiles and square panes.
  'P159':{dado:1.36,mid:1.76,top:2.66,colour:0xe2dfd9,joints:.2,frame:0xe3e3e0,post:0xe4e4df,bay:6.4,panes:6},
  // Jinwi (#33449, #33448) and Pyeongtaek Jije (#285, #2778): polished stone
  // below, green posts, a low row of vents and tall windows up to the roof.
  'P161':{dado:1.22,mid:1.52,top:2.95,colour:0xc4c8c5,frame:0xdcdddb,post:0x4aa07a,bay:4.8,panes:4},
  'P164':{dado:1.24,mid:1.56,top:2.95,colour:0xb7b5ae,frame:0xd6d7d3,post:0x4f8a66,bay:4.8,panes:4}
}

// Ribbed cream sheets in a green frame. Banghak (#785) has windows all along,
// Nokcheon (#786, #29600, #33392) a small one in every fourth bay.
const ribbed:Record<string,{sheet:number;paint:number;rails:number[];window:[number,number];every:number}>={
  '115':{sheet:0xe2dfcf,paint:0x7f9a86,rails:[.14,1.04,2.22],window:[1.08,2.18],every:1},
  '117':{sheet:0xe6e4d6,paint:0x7f9e86,rails:[.14,1.16,2.14],window:[1.2,2.1],every:4}
}

// Only the Seoul-bound wall of these two has been seen (#5961, #2023, #993).
const northOnly=new Set(['P151','P159'])

/** Running direction served by the side platform at `x`: 1 away from the head of the line. */
export function bound(c:Course,d:number,x:number){
  const gap=gapAt(c,d)
  return Math.sign(gap/2-x)===Math.sign(gap)?c.dir:-c.dir
}

export function platformBack(b:Batch,id:string,x:number,s:number,a:number,z:number,f:number,roof:number,tile?:number){
  if(northOnly.has(id)&&s!==b.course.dir)return false
  const wall=paned[id]
  if(wall){
    const q=x-s*.16,low=f+wall.dado,mid=f+wall.mid,top=Math.min(f+wall.top,roof-.12)
    b.sweep('base',a,z,[[x,-1.3],[x,low],[q,low],[q,f]],tile??wall.colour)
    b.sweep('rubber',a,z,[[q-s*.012,f],[q-s*.012,f+.12],[q,f+.12]],0x2b2d2f)
    b.sweep('cement',a,z,[[q-s*.03,low-.05],[q-s*.03,low],[q,low]],0xa3a5a2)
    if(wall.joints)for(let h=.33;h<wall.dado-.06;h+=wall.joints)b.sweep('base',a,z,[[q-s*.004,f+h],[q-s*.004,f+h+.01]],0xb3b0a9)
    b.sweep('base',a,z,[[x,top],[x,roof],[q,roof],[q,top]],0xe0e0dc)
    b.sweep('glass',a,z,[[x-s*.06,low],[x-s*.06,top]],0x9fb7bd)
    for(const h of [low+.035,mid,(mid+top)/2,top])b.sweep('steel',a,z,[[x-s*.02,h-.035],[x-s*.12,h-.035],[x-s*.12,h+.035],[x-s*.02,h+.035]],wall.frame)
    const n=Math.round((z-a)/wall.bay),pitch=(z-a)/n
    for(let i=0;i<=n;i++){
      b.box('paint',Math.min(z-.14,Math.max(a+.14,a+i*pitch)),x-s*.11,(low+roof)/2,.24,roof-low,.28,wall.post)
      if(i<n)for(let j=1;j<wall.panes;j++)b.box('steel',a+(i+j/wall.panes)*pitch,x-s*.07,(low+top)/2,.1,top-low,.055,wall.frame)
    }
    return true
  }
  if(id==='P151'){
    // Dangjeong (#33596, #5961, #2023): brick dado, dark timber slats and a
    // green glazed band which leans in under the roof.
    const q=x-s*.2,low=f+1.06,high=f+2.24,top=f+2.86,eave=Math.max(top+.1,roof-.16),green=0x2f8f74
    b.sweep('base',a,z,[[x,-1.3,.6],[x,top],[x-s*.04,top],[x-s*.04,low],[q,low],[q,f,.8]],tile??0x8a5a4c)
    for(let h=.14;h<1;h+=.15)b.sweep('base',a,z,[[q-s*.004,f+h],[q-s*.004,f+h+.012]],0xa58c80)
    b.sweep('cement',a,z,[[q-s*.03,low-.07],[q-s*.03,low],[x-s*.04,low]],0x86807a)
    b.sweep('base',a,z,[[x-s*.046,low],[x-s*.046,high]],0x1d1815)
    for(let h=low+.05;h<high-.04;h+=.115)b.sweep('base',a,z,[[x-s*.05,h],[x-s*.1,h],[x-s*.1,h+.062],[x-s*.05,h+.062]],0x5b4438)
    b.sweep('glass',a,z,[[x-s*.06,high],[x-s*.06,top],[x-s*.62,eave]],0x8fc4aa)
    for(const h of [high,top])b.sweep('steel',a,z,[[x-s*.07,h-.03],[x-s*.12,h-.03],[x-s*.12,h+.03]],green)
    for(let d=a+.05;d<=z;d+=2.1){
      b.box('base',d,x-s*.09,(low+high)/2,.09,high-low,.09,0x49362c)
      b.box('steel',d,x-s*.09,(high+top)/2,.07,top-high,.06,green)
      b.rod('steel',b.coord(d,x-s*.09,top),b.coord(d,x-s*.62,eave),.03,green)
    }
    return true
  }
  if(id==='118'&&bound(b.course,(a+z)/2,x)===1){
    // Wolgye platform 2 (#787): ivory panels with dark joints, and a wire
    // fence on top which leans in over the platform.
    const top=f+2.22,q=x-s*.16,n=Math.round((z-a)/1.9),pitch=(z-a)/n
    b.sweep('base',a,z,[[x,-1.3,.6],[x,top],[q,top],[q,f,.8]],0xe3dfd2,2)
    b.sweep('cement',a,z,[[q-s*.02,f],[q-s*.02,f+.12],[q,f+.12]],0x8d8a82)
    b.sweep('base',a,z,[[q-s*.004,f+1.12],[q-s*.004,f+1.135]],0x8f8b80)
    const lean=(t:number):[number,number]=>[x-s*(.08+.5*t),top+.72*t]
    for(let t=0;t<=1;t+=.25){const [u,h]=lean(t);b.sweep('steel',a,z,[[u,h-.012],[u-s*.012,h+.012]],0x7f8683)}
    for(let i=0;i<=n;i++){
      const d=Math.min(z-.05,Math.max(a+.05,a+i*pitch))
      b.box('base',d,q-s*.004,f+1.15,.012,2.1,.035,0x7c7970)
      b.rod('steel',b.coord(d,...lean(0)),b.coord(d,...lean(1)),.022,0x6d7472)
    }
    return true
  }
  if(id==='118'){
    // Wolgye platform 1 (#27805, #3469; which side #27805 shows is assumed): ribbed white sheets between green rails, with a
    // small window in every other bay.
    const top=Math.min(f+2.62,roof-.1),q=x-s*.07,green=0x5f9f7e,n=Math.round((z-a)/4.8),pitch=(z-a)/n
    b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.16],[x-s*.2,f+.16],[x-s*.2,f]],0x9b9c98,2)
    b.sweep('roof-deck',a,z,[[x-s*.02,f+.16],[x-s*.02,top]],0xe6e8e4,.8,6)
    b.sweep('base',a,z,[[x+s*.02,top],[x+s*.02,f+.16]],0xd9dbd6)
    for(const h of [.2,1.06,1.92,top-f])b.sweep('paint',a,z,[[x-s*.02,f+h-.04],[x-s*.1,f+h-.04],[x-s*.1,f+h+.04],[x-s*.02,f+h+.04]],green)
    for(let i=0;i<=2*n;i++)b.box('paint',Math.min(z-.05,Math.max(a+.05,a+i*pitch/2)),q,(f+.16+top)/2,.08,top-f-.16,.1,green)
    for(let i=0;i<n;i+=2){
      const d=a+(i+.25)*pitch
      b.box('steel',d,x-s*.045,f+1.49,1.16,.8,.05,0x2e3332)
      b.box('glass',d,x-s*.075,f+1.49,1.04,.68,.02,0x9fb9b4)
    }
    return true
  }
  const ribs=ribbed[id]
  if(ribs){
    const top=roof-.06,q=x-s*.09,n=Math.round((z-a)/1.24),pitch=(z-a)/n
    b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.08],[x-s*.2,f+.08],[x-s*.2,f]],0x9b9c98,2)
    const [low,high]=ribs.window,sheets=ribs.every===1?[[.08,low],[high,top-f]]:[[.08,top-f]]
    for(const [u,v] of sheets){
      b.sweep('roof-deck',a,z,[[x-s*.02,f+u],[x-s*.02,f+v]],ribs.sheet,.8,6)
      b.sweep('base',a,z,[[x+s*.02,f+v],[x+s*.02,f+u]],ribs.sheet)
    }
    for(const h of ribs.rails)b.sweep('paint',a,z,[[x-s*.02,f+h-.035],[x-s*.1,f+h-.035],[x-s*.1,f+h+.035],[x-s*.02,f+h+.035]],ribs.paint)
    for(let i=0;i<=n;i++)b.box('paint',Math.min(z-.05,Math.max(a+.05,a+i*pitch)),q,(f+.08+top)/2,.06,top-f-.08,.075,ribs.paint)
    if(ribs.every===1){
      b.sweep('glass',a,z,[[x-s*.02,f+low],[x-s*.02,f+high]],0xb8cdd0)
      for(const h of [low+.03,high-.03])b.sweep('steel',a,z,[[x-s*.03,f+h-.03],[x-s*.08,f+h-.03],[x-s*.08,f+h+.03],[x-s*.03,f+h+.03]],0xe3e4e0)
      for(let i=0;i<n;i++)b.box('steel',a+(i+.5)*pitch,x-s*.055,f+(low+high)/2,.05,high-low,.05,0xe3e4e0)
    }else for(let i=1;i<n;i+=ribs.every){
      b.box('steel',a+(i+.5)*pitch,x-s*.045,f+(low+high)/2,.05,high-low,pitch-.14,0x2e3332)
      b.box('glass',a+(i+.5)*pitch,x-s*.075,f+(low+high)/2,.02,high-low-.12,pitch-.26,0x9fb9b4)
    }
    return true
  }
  if(id==='P170'){
    // Bongmyeong (#33432, #34889): translucent blue sheets in a steel frame.
    const top=f+2.02,sheet=0x2f8fd0,head=2.02
    b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.12],[x-s*.16,f+.12],[x-s*.16,f]],0x9b9c98,2)
    for(const [u,v] of [[.05,.07],[.07,.05]])b.sweep('base',a,z,u<v?[[x-s*u,f+.12],[x-s*u,top]]:[[x-s*u,top],[x-s*u,f+.12]],sheet)
    for(const h of [.18,head*.67,head])b.sweep('steel',a,z,[[x-s*.02,f+h-.025],[x-s*.12,f+h-.025],[x-s*.12,f+h+.025],[x-s*.02,f+h+.025]],0xb4bcbf)
    for(let d=a+.05;d<=z;d+=1.55)b.box('steel',d,x-s*.07,f+.12+(head-.12)/2,.1,head-.12,.05,0xb4bcbf)
    return true
  }
  if(id==='119'){
    // Platform 1 of Kwangwoon University (#20627, #21434): white posts on a
    // pink rendered parapet with blind arches, and two steel rails on top.
    const top=f+.98,q=x-s*.24,n=Math.max(1,Math.round((z-a)/5.6)),pitch=(z-a)/n
    b.sweep('base',a,z,[[x,-1.3,.6],[x,top],[q,top],[q,f,.8]],0xd3a99a,2)
    b.sweep('base',a,z,[[q-s*.02,f],[q-s*.02,f+.14],[q,f+.14]],0x6d6864)
    for(const h of [.16,.34])b.sweep('steel',a,z,[[x-s*.1,top+h-.02],[x-s*.14,top+h-.02],[x-s*.14,top+h+.02],[x-s*.1,top+h+.02]],0xaeb4b5)
    for(let i=0;i<=n;i++){
      const d=Math.min(z-.2,Math.max(a+.2,a+i*pitch))
      b.box('base',d,x-s*.12,(f+roof)/2,.36,roof-f,.36,0xe4e2dc)
      if(i===n)break
      for(let j=0;j<4;j++){
        const m=a+(i+(j+.75)/4.5)*pitch,w=.27
        for(const o of [-w,w])b.box('base',m+o,q-s*.012,f+.42,.025,.4,.045,0xb98d7f)
        for(let k=0;k<4;k++){
          const at=(t:number)=>b.coord(m+w*Math.cos(t*Math.PI/4),q-s*.012,f+.62+w*Math.sin(t*Math.PI/4))
          b.rod('base',at(k),at(k+1),.0225,0xb98d7f)
        }
      }
    }
    return true
  }
  if(id==='122'){
    // Hankuk University of Foreign Studies (#790, #23749): an unbroken fence
    // of dark pickets, a little higher than the hoops at the train side.
    b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.05],[x-s*.2,f+.05],[x-s*.2,f]],0x9b9c98,2)
    for(const h of [.16,1.34])b.sweep('steel',a,z,[[x-s*.08,f+h-.025],[x-s*.13,f+h-.025],[x-s*.13,f+h+.025],[x-s*.08,f+h+.025]],0x777069)
    for(let d=a+.07;d<z;d+=.14)b.box('steel',d,x-s*.105,f+.75,.024,1.16,.024,0x777069)
    return true
  }
  if(id==='P156'||id==='P174'||id==='P177'){
    // Seryu (#799, #28778), Baebang (#18862, #34883) and Sinchang (#26724,
    // #31533): separate hoops along the edge of the open side.
    b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.02],[x-s*.3,f+.02]],0x9b9c98,2)
    passingRails(b,x-s*.72,s,a,z,f,false)
    return true
  }
  return false
}

/** Dobong (#784, #4168): pale stone slabs below the windows of station-glazing.json,
 * a steel ledge, and ribbed white sheets above them. */
export function stoneDado(b:Batch,x:number,s:number,a:number,z:number,f:number,roof:number){
  const q=x-s*.1,top=f+1.28,head=f+2.86
  b.sweep('base',a,z,[[x-s*.05,top],[q,top],[q,f]],0xc3c3bc)
  b.sweep('rubber',a,z,[[q-s*.01,f],[q-s*.01,f+.1],[q,f+.1]],0x2b2d2f)
  b.sweep('base',a,z,[[q-s*.004,f+.68],[q-s*.004,f+.692]],0x77776f)
  b.sweep('steel',a,z,[[x-s*.05,top+.07],[q-s*.05,top+.05],[q-s*.05,top-.03],[q,top-.03]],0x9ca1a3)
  for(let d=a+.6;d<z;d+=1.2)b.box('base',d,q-s*.003,f+.69,.008,1.17,.012,0x77776f)
  b.sweep('roof-deck',a,z,[[x-s*.075,head+.05],[x-s*.075,roof]],0xe3e4e0,.8,6)
}

/** Steel hoops with pickets, 2.4 m long, inside the edge of a through road. */
export function passingRails(b:Batch,edge:number,s:number,a:number,z:number,f:number,marked=true){
  const x=edge+s*.62,n=Math.max(1,Math.floor((z-a-.6)/2.65)),pitch=(z-a-.6)/n,half=pitch/2-.12
  for(let i=0;i<n;i++){
    const d=a+.3+(i+.5)*pitch
    for(const [h,r] of [[1.1,.05],[.94,.032],[.2,.032]])b.box('steel',d,x,f+h,r,r,2*half,0xa9adac)
    for(const o of [-1,1]){
      b.box('steel',d+o*half,x,f+.55,.05,1.1,.05,0xa9adac)
      if(marked)b.box('paint',d+o*half,x,f+.98,.062,.16,.062,0xd9a72c)
    }
    for(let j=1;j<14;j++)b.box('steel',d-half+j*half/7,x,f+.57,.016,.74,.016,0x9a9e9d)
    if(marked&&i%8===3){
      b.box('steel',d,x+s*.045,f+.66,.02,.64,.86,0xb8bbb9)
      b.face('caution-plate',d,x+s*.058,f+.66,.84,.62,s*HALF)
    }
  }
}

/** Green squares in the tiled ceiling under Jemulpo station hall (#2041). */
export function jemulpoCeiling(b:Batch,left:number,right:number,a:number,z:number,y:number){
  const m=(left+right)/2,q=Math.min(1.9,(right-left)/2-1.2),n=Math.floor((z-a)/8.4),mid=(a+z)/2,green=0x6fa58c
  const strip=(p:number,r:number,l:number,t:number)=>b.sweep('base',p,r,[[l,y-.009],[t,y-.009]],green,1,8)
  for(let i=0;i<n;i++){
    const d=mid+(i-(n-1)/2)*8.4
    for(const o of [-1,1]){
      strip(d+o*1.95-.45,d+o*1.95+.45,m-q,m+q)
      strip(d-1.5,d+1.5,m+o*(q-.45)-.45,m+o*(q-.45)+.45)
    }
  }
}

/** Patterned paving, laid just above the plain floor of a platform. */
export function pavingPattern(b:Batch,id:string,left:number,right:number,a:number,z:number,f:number,steps:number){
  const stone=openPaving(b.course.line.code,id)
  if(id==='120'){
    // Seokgye (#268, #26743): grey bands along the platform, 0.6 m apart.
    const l=left+1.25,r=right-1.25,n=Math.max(1,Math.round((r-l)/1.2)),w=(r-l)/n
    for(let i=0;i<n;i++){
      const u=l+(i+.25)*w,v=u+w/2,open=v>(l+r)/2-1.1&&u<(l+r)/2+1.1
      // The bands beside the steps go on past their opening.
      for(const [p,q] of open?[[a+.3,steps-7],[steps+7,z-.3]]:[[a+.3,z-.3]])b.sweep(stone,p,q,[[u,f+.005],[v,f+.005]],0x85827c,2.12)
    }
  }else if(id==='P142'||id==='P154'){
    // Gasan (#543) and Hwaseo (#797): plain grey slabs along the doors, waved
    // tiles behind, green at Gasan.
    const [l,r]=left>0?[left+1.9,right-.35]:[left+.35,right-1.9]
    b.sweep('wave-tile',a+.3,z-.3,[[l,f+.005],[r,f+.005]],id==='P142'?0x73887a:0x74776f,.8)
  }else if(id==='158'){
    // Jemulpo (#2041): thin pale strips across and along the dark stone.
    for(let d=a+2.1;d<z-.4;d+=4.2)b.sweep(stone,d-.09,d+.09,[[left+1.25,f+.0045],[right-1.25,f+.0045]],0xc9c6bd,2.12)
    for(const o of [-1,1])b.sweep(stone,a+.3,z-.3,[[(left+right)/2+o*1.05-.09,f+.005],[(left+right)/2+o*1.05+.09,f+.005]],0xc9c6bd,2.12)
  }else if(id==='148'){
    // Bucheon (#275, #27779): single black stones in a pale polished floor.
    const m=(left+right)/2,o=Math.min(1.7,(right-left)/2-1.5)
    for(let i=0,d=a+1.6;d<z-1;i++,d+=2.1)for(const k of i%2?[-.1,.62]:[-1,1]){
      const x=m+k*o
      b.sweep(stone,d-.15,d+.15,[[x-.3,f+.005],[x+.3,f+.005]],0x3a3634,2.12)
    }
  }else if(id==='P157'){
    // Byeongjeom (#800): darker brown slabs in patches among the grey ones.
    const l=left+1.3,n=Math.floor((right-left-2.6)/.6)
    for(let i=0,d=a+.8;d<z-2;i++,d+=1.8){
      const h=(i*7919+13)%23
      if(h>13)continue
      const j=h*5%Math.max(1,n-1),w=h%3?1.2:.6
      b.sweep(stone,d,d+(h%2?1.8:1.2),[[l+j*.6,f+.005],[l+j*.6+w,f+.005]],0x8a7567,2.12)
    }
  }else if(id==='P157-1'){
    // Seodongtan (#30609, #803): a dark strip along the middle, under the posts.
    const m=(left+right)/2
    b.sweep(stone,a+.3,z-.3,[[m-.38,f+.005],[m+.38,f+.005]],0x4a4b4e,2.12)
  }else if(id==='P171'){
    // Ssangyong (#289): dark square frames in a row behind the posts. Their
    // spacing along the platform is an estimate.
    const [l,r]=left>0?[right-3.5,right-1.1]:[left+1.1,left+3.5]
    for(let d=a+4;d<z-4;d+=7.2){
      for(const o of [-1,1])b.sweep(stone,d+o*.9-.3,d+o*.9+.3,[[l,f+.005],[r,f+.005]],0x55565a,2.12)
      for(const [u,v] of [[l,l+.6],[r-.6,r]])b.sweep(stone,d-.6,d+.6,[[u,f+.005],[v,f+.005]],0x55565a,2.12)
      b.sweep(stone,d-.6,d+.6,[[l+.6,f+.005],[r-.6,f+.005]],0x9b8a7b,2.12)
    }
  }else if(id==='121'){
    // Sinimun (#789, #26742): grey strips cross every 0.9 m both ways.
    const l=left+(left>0?1.25:.5),r=right-(left>0?.5:1.25),n=Math.max(1,Math.round((r-l)/.9)),w=(r-l)/n
    for(let i=0;i<n;i++)b.sweep(stone,a+.3,z-.3,[[l+(i+.34)*w,f+.005],[l+(i+.66)*w,f+.005]],0x85837f,2.12)
    for(let d=a+.8;d<z-.6;d+=.9)b.sweep(stone,d-.15,d+.15,[[l,f+.0045],[r,f+.0045]],0x85837f,2.12)
  }
}

// Baebang (#19100, #31538): white panelled vaults in a row beside the bank,
// the one over the entrance higher. The limits along the track are those of
// the mapped building. It stands clear of the mapped sidings, so its depth
// and height are estimates.
export function baebangHall(b:Batch,st:Platform,ground=-1.6,band?:string){
  const s=b.course.dir,near=s*(24.4+gapAt(b.course,st.d)/2),deep=11
  const at=(d:number)=>st.d+s*d,floor=ground-.6
  for(let i=0;i<7;i++){
    const tall=i===4,p=at(-45+i*8.2),q=at(-45+i*8.2+7.5),a=Math.min(p,q),z=Math.max(p,q),h=ground+(tall?12.6:9.2),mid=ground+7.6
    const line=Array.from({length:9},(_,j):ProfilePoint=>{
      const t=j/8*Math.PI
      return [near+s*deep*(1-Math.cos(t))/2,h-2.6+2.6*Math.sin(t)]
    })
    const ring:ProfilePoint[]=[[near,floor],...line,[near+s*deep,floor]]
    b.sweep('base',a,z,s>0?ring:ring.toReversed(),0xdfe2e2,3,6)
    for(const d of [a,z])for(let j=1;j<ring.length;j++){
      const [u,y]=ring[j-1],[v,w]=ring[j]
      b.quad('base',b.coord(d,u,floor),b.coord(d,v,floor),b.coord(d,v,w),b.coord(d,u,y),0xd3d7d8,3)
    }
    // Panel joints, and glass between the vaults.
    for(let k=1;k<5;k++)b.box('steel',a+k*(z-a)/5,near+s*(deep+.02),(floor+h-2.6)/2,.05,h-2.6-floor,.05,0x9aa3a6)
    if(i<6){
      const e=at(-45+i*8.2+7.85)
      b.box('steel',e,near+s*deep/2,(floor+mid)/2,deep-1.6,mid-floor,.9,0x6f9d98)
    }
    if(tall){
      b.box('base',(a+z)/2,near+s*(deep+1.3),ground+3.5,3,.4,12,0xe6e8e8)
      b.box('steel',(a+z)/2,near+s*(deep+.05),ground+1.7,.12,3,6.6,0x3f5a63)
      b.box('base',(a+z)/2,near+s*(deep+2.84),ground+3.5,.06,.55,8,0x2459a8)
      if(band)b.face(band,(a+z)/2,near+s*(deep+2.875),ground+3.5,4.7,.55,s*HALF)
    }
  }
}

// Bucheon (#24944, #27779, #4335): a tiled wall behind the tracks under the
// station building. The picture repeats every 48 tiles and is symmetrical.
// Each run is [first column, last column, bottom row, top row, colour], read
// from the flower outwards. Tiles are taken as 0.2 m, an estimate.
const [red,brown,wine,teal,navy]=[0xb5483c,0x45332f,0x7d3a3c,0x74868a,0x2d4a78]
const mural:[number,number,number,number,number][]=[
  [2,2,2,4,red],[3,3,1,2,red],[4,8,1,1,red],[9,11,1,2,red],[10,10,3,3,red],[12,13,0,1,red],[14,18,0,0,red],[19,20,0,1,red],[21,24,2,2,red],
  [0,7,0,0,brown],[7,7,-2,-1,brown],[8,11,-2,-2,brown],[12,12,-2,-1,brown],[13,20,-1,-1,brown],[21,21,-1,0,brown],[22,24,0,0,brown],
  [0,0,1,7,brown],[1,1,1,1,brown],[0,0,10,10,teal],[0,2,9,9,teal],[1,3,8,8,teal],[3,4,7,7,teal],[4,5,6,6,teal],
  [0,0,8,8,wine],[1,1,7,7,wine],[2,2,6,6,wine],[3,3,5,5,wine],[10,10,5,5,wine],[0,4,-2,-2,navy],[0,1,-3,-3,navy],[0,0,-4,-4,navy],
  [0,0,-6,-6,wine],[1,1,-7,-7,wine],[0,0,-8,-8,wine],[7,7,-6,-6,wine],[8,8,-7,-7,wine],[9,9,-8,-8,wine],[10,10,-7,-7,wine],[11,11,-6,-6,wine]
]
export function bucheonTiles(b:Batch,a:number,z:number,x:number,s:number,f:number,axis:(d:number)=>number){
  const tile=.2,base=f+2,n=Math.max(1,Math.floor((z-a)/(48*tile))),mid=(a+z)/2
  b.sweep('wall-square',a,z,[[x-s*.03,-1.2],[x-s*.03,f+4.4]],0xd3d2ca,.8,8,axis)
  for(let i=0;i<n;i++){
    const centre=mid+(i-(n-1)/2)*48*tile
    for(const [from,to,low,high,colour] of mural)for(const k of from===0?[1]:[1,-1]){
      const u=from===0?-to:from,p=centre+k*(u-.5)*tile,q=centre+k*(to+.5)*tile
      b.sweep('base',Math.min(p,q),Math.max(p,q),[[x-s*.036,base+low*tile],[x-s*.036,base+(high+1)*tile]],colour,1,12,axis)
    }
  }
}
