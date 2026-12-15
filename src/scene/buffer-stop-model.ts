import type {Batch} from './geometry.ts'
import {canvasMap} from './materials.ts'
import type {bufferSite} from './buffer-stop.ts'

// Common visual model. SR 도시철도 시스템 일반, fig. 6-11(g) and
// table 8-14: four black wedges on a 400 mm white end-of-track board.
function finish(b:Batch,striped:boolean){
  const key=striped?'buffer-stripes':'buffer-marker'
  if(!b.kit.has(key)){
    const texture=canvasMap(256,striped?44:256,(p,w,h)=>{
      p.fillStyle=striped?'#edb32d':'#fffef1'
      p.fillRect(0,0,w,h)
      p.fillStyle='#151518'
      if(striped){
        for(let x=-22;x<=w;x+=42){
          p.beginPath()
          p.moveTo(x,h);p.lineTo(x+23,0);p.lineTo(x+44,0);p.lineTo(x+21,h);p.fill()
        }
      }else{
        p.translate(128,128)
        for(let i=0;i<4;i++){
          p.beginPath()
          p.moveTo(0,0);p.lineTo(-64,-128);p.lineTo(64,-128);p.fill()
          p.rotate(Math.PI/2)
        }
      }
    })
    b.kit.sign(key,texture,.72)
  }
  b.ownSign(key)
  return key
}

// d is the leading face of the rubber pads. All hardware is behind it.
// Dimensions and styles of the frames are estimates for the simulation.
export function stop(b:Batch,d:number,x:number,dir:number){
  const tyre=b.course.line.train.code==='Kj'
  const compact=tyre||b.course.line.code==='Kk'
  const w=tyre?1.86:2.28,y=compact?.83:1.03
  const at=(a:number)=>d+dir*a
  const yaw=dir<0?Math.PI:0
  b.box('cement',at(1.15),x,-.25,w+.22,.39,2.22,0x898a86)
  for(const side of [-1,1]){
    const axis=x+side*(tyre?.67:.75)
    b.box('steel',at(1.14),axis,.11,.28,.22,2.08,0x3f4444)
    b.box('steel',at(.46),axis,y*.5,.24,y,.24,0x55595b)
    b.rod('steel',b.coord(at(.52),axis,y+.04),b.coord(at(2.06),axis,.18),.098,0x545553,.19)
    b.box('rubber',at(.089),axis,y,.34,.4,.178,0x282c2b)
    b.box('steel',at(.208),axis,y,.43,.445,.064,0x6b6b61)
    for(const row of [.77,1.82]){
      b.box('paint',at(row),axis,.213,.395,.115,.13,0xd2a036)
      for(const u of [-1,1])b.pole('steel',at(row),axis+u*.149,.284,.024,.04,0x77736a)
    }
  }
  b.box('steel',at(.395),x,y,w,.41,.36,0x333633)
  b.face(finish(b,true),at(.211),x,y,w-.025,.37,yaw)
  b.pole('steel',at(.48),x,y+.72,.042,1.21,0x7c827c)
  b.box('steel',at(.48),x,y+.68,.442,.442,.081,0x3a3e3d)
  b.face(finish(b,false),at(.435),x,y+.68,.4,.4,yaw)
  b.box('rubber',at(.47),x,y+1.08,.236,.205,.156,0x272825)
  b.box('red',at(.382),x,y+1.08,.148,.106,.024,0xe42118)
}

export function endOfTrack(b:Batch,site:NonNullable<ReturnType<typeof bufferSite>>,gap:number){
  const {face,dir}=site
  stop(b,face,0,dir)
  stop(b,face,gap,dir)
  const back=face+dir*2.4
  if(b.course.tunnel(face)){
    b.box('cement',back,gap/2,2.65,gap+6.1,6.64,.42,0x797773)
    b.box('steel',back-dir*.23,gap/2,4.48,gap+5.74,.2,.15,0x464441)
  }else if(b.course.line.code!=='K9'){
    // Seal the end of the elevated deck and return its handrails.
    b.box('cement',back,gap/2,-.83,gap+4.36,1.44,.43,0xaca99d)
    for(let i=0;i<=6;i++)b.pole('steel',back,(gap+3.7)*i/6-1.85,.49,.034,1.28,0x6c7679)
    for(const h of [.36,.72,1.08])b.box('steel',back,gap/2,h,gap+3.78,.057,.065,0x88969b)
  }
}
