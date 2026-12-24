import type {Line} from '../../lines.ts'
import {HALF,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'

// Fittings that return on the platforms of the older sections of Lines 3 and
// 4: Samgakji (#20129), Suyu (#20119), Nambu Bus Terminal (#20114), Daecheong
// (#18761) and Nokbeon (#4688). They are a common set. Where each one stands
// along a platform is an estimate, see docs/seoul-line34-platforms.md.
export const metroKit=(line:Line,code:string)=>{
  const n=+code
  return line.code==='K3'&&n>=320&&n<=349||line.code==='K4'&&n>=413&&n<=434&&n!==431
}

const notice='metro-notice',sos='metro-sos'
function prints(b:Batch,key:string){
  if(!b.kit.has(key)){
    if(key===sos)b.kit.sign(key,canvasMap(128,512,p=>{
      p.fillStyle='#b02a2c';p.fillRect(0,0,128,512)
      p.fillStyle='#f6f4f0';p.textAlign='center';p.textBaseline='middle'
      p.font='800 46px '+stationFont(false,'비상');p.fillText('SOS',64,52,112)
      p.fillRect(16,96,96,4)
      p.font='700 40px '+stationFont(false,'비상')
      ;[...'비상전화'].forEach((c,i)=>p.fillText(c,64,150+i*52))
      p.fillStyle='#d8dadb';p.fillRect(20,372,88,116)
      p.fillStyle='#2a2d30';p.beginPath();p.arc(64,410,20,0,Math.PI*2);p.fill()
      for(let i=0;i<3;i++)p.fillRect(38,444+i*13,52,6)
    }),.8)
    else b.kit.sign(key,canvasMap(1024,340,p=>{
      p.fillStyle='#c9cccd';p.fillRect(0,0,1024,340)
      p.fillStyle='#26407e';p.fillRect(0,0,1024,58)
      p.fillStyle='#f6f6f2';p.textAlign='center';p.textBaseline='middle'
      p.font='700 34px '+stationFont(false,'안내');p.fillText('고객 안내 게시판',512,31,420)
      // Five plain sheets: a coloured head or picture field over lines of text.
      const sheets=[['#f4f3ee','#3f7f9c'],['#ecd9b4','#c4703a'],['#f4f3ee','#5b8a55'],['#dfe7ea','#7b4a78'],['#f4f3ee','#2f5f9a']]
      sheets.forEach(([paper,hue],i)=>{
        const x=22+i*199
        p.fillStyle=paper;p.fillRect(x,74,184,250)
        p.fillStyle=hue;p.fillRect(x,74,184,i%2?118:44)
        p.fillStyle='#6b7073'
        for(let y=i%2?210:138,j=0;y<306;y+=17,j++)p.fillRect(x+16,y,j%4===3?92:152,5)
      })
    }),.62)
  }
  b.ownSign(key)
  return key
}

/** Notice board on the wall. s points from the wall to the platform. */
export function noticeBoard(b:Batch,d:number,x:number,y:number,s:number){
  b.box('steel',d,x+s*.03,y,.05,1.03,3.03,0xa9adaf)
  b.face(prints(b,notice),d,x+s*.062,y,2.96,.98,s*HALF)
}
/** Recessed hydrant door with its red lamp, and an extinguisher on the floor. */
export function hydrant(b:Batch,d:number,x:number,s:number,f:number){
  b.box('steel',d,x+s*.025,f+.92,.05,1.5,.78,0xb3b7b9)
  b.box('steel',d,x+s*.055,f+.92,.012,1.4,.68,0xc3c7c8)
  b.box('paint',d,x+s*.064,f+1.36,.008,.12,.4,0xa8302c)
  b.box('red',d+.2,x+s*.07,f+1.77,.06,.09,.09,0xb8302a)
  extinguisher(b,d+.62,x+s*.17,f)
}
export function extinguisher(b:Batch,d:number,x:number,f:number){
  b.pole('paint',d,x,f+.03,.13,.06,0x2b2c2e)
  b.pole('paint',d,x,f+.29,.078,.46,0xb3272a)
  b.pole('paint',d,x,f+.55,.035,.08,0x2b2c2e)
  b.box('base',d,x,f+.33,.16,.13,.06,0xe9e7e0)
}
/** Red and grey pillar with the emergency telephone. */
export function sosPillar(b:Batch,d:number,x:number,s:number,f:number){
  b.box('steel',d,x+s*.17,f+.9,.3,1.8,.38,0x8d9294)
  b.box('paint',d,x+s*.33,f+.9,.02,1.72,.36,0xa8302c)
  b.face(prints(b,sos),d,x+s*.343,f+1.12,.33,1.24,s*HALF)
  b.box('paint',d,x+s*.2,f+2.16,.38,.38,.04,0xb52a2e)
  b.box('steel',d,x+s*.05,f+2.16,.1,.05,.03,0x8d9294)
}
/** Blue cabinet with smoke hoods and first aid, behind two glazed doors. */
export function reliefLocker(b:Batch,d:number,x:number,s:number,f:number){
  b.box('paint',d,x+s*.23,f+.92,.44,1.8,1.02,0x2f5f9e)
  for(const o of [-.25,.25]){
    b.box('glass',d+o,x+s*.455,f+1.14,.012,1.06,.42,0x8fb0c8)
    for(const h of [.82,1.16,1.5])b.box('base',d+o,x+s*.452,f+h,.006,.16,.36,[0xd9d6c8,0xc9863a,0xb7c3cb][Math.round((h-.82)/.34)])
  }
  b.box('paint',d,x+s*.456,f+.32,.014,.42,.94,0x274f86)
  b.box('light',d,x+s*.456,f+1.75,.014,.1,.94,0xe6ebee)
}

/** What stands in one 4.7 m bay of the wall behind a side platform. `slot`
 *  counts the bays along increasing kilometres, `name` is the foot of a
 *  name board in the bay. */
export function wallKit(b:Batch,slot:number,d:number,x:number,s:number,f:number,name:number|undefined,dir:number){
  // Benches stand below bays 4 and 8 on either side of the middle.
  if(name!==undefined&&slot%4!==0&&slot%2===0)noticeBoard(b,d,x,name-.52,s)
  const joint=d+2.35*dir
  if(slot===2||slot===-7||slot===9)hydrant(b,joint,x,s,f)
  else if(slot===5||slot===-4)sosPillar(b,joint,x,s,f)
  else if(slot===-6)reliefLocker(b,joint,x,s,f)
}
