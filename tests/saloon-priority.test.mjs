import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec,lineOneCars} from '../src/train/fleet.ts'
import {saloonProfile,seatKind,seatColour} from '../src/train/saloon-profile.ts'
import {lineFiveBench,lineFiveSeats} from '../src/train/line5.ts'
import {shapedBench} from '../src/train/saloon-seats.ts'
import {CoachMesh,upholstery} from '../src/train/geometry.ts'

test('Kg pan and back colours follow the same seat kinds at both detail levels',()=>{
  const f=getTrainSpec('Kg'),plan=saloonProfile(f)
  assert.deepEqual(['regular','priority','maternity'].map(kind=>seatColour(plan,kind)),
    [0x365d9b,0xc37a41,0xc34e7d])
  for(const side of [-1,1])for(const mid of [-4.72,0,4.72])for(const detailed of [true,false]){
    const mesh=new CoachMesh(detailed),colours=[]
    mesh.upholsteredPad=(_,colour)=>colours.push(colour)
    mesh.box=(finish,colour)=>{if(finish===upholstery)colours.push(colour)}
    shapedBench(mesh,f,side,mid,false)
    const expected=Array.from({length:plan.count},(_,i)=>seatColour(plan,seatKind(f,side,mid,i)))
    assert.deepEqual(colours,expected.flatMap(c=>[c,c]))
  }
})

function places(f,count){
  const seats=[]
  for(const side of [-1,1])for(let i=1;i<f.doors.length;i++){
    const mid=(f.doors[i-1]+f.doors[i])/2
    for(let j=0;j<count;j++){
      if(seatKind(f,side,mid,j)==='maternity')seats.push([side,mid,j])
    }
  }
  return seats
}

test('Seoul Metro reserves two places on one central bank, clear of the short end banks',()=>{
  for(const line of ['K2','K2D','K2S','K3','K4','K5','K6','K7','K8']){
    const f=getTrainSpec(line),n=saloonProfile(f)?.count??6
    assert.deepEqual(places(f,n),[[1,0,0],[1,0,n-1]],line)
    for(const s of [-1,1])for(const z of [-8.5,8.5]){
      for(let i=0;i<3;i++)assert.equal(seatKind(f,s,z,i,true),'priority',line)
    }
  }
})

test('Woojin seat width, colours and occupancy agree on both sides',()=>{
  const f=getTrainSpec('K5')
  const {ordinary,accessible,pregnant,priority}=lineFiveSeats
  for(const s of [-1,1]){
    const seats=lineFiveBench(-1.55,1.55,s)
    for(const [j,seat] of seats.entries()){
      const pink=seatKind(f,s,0,j)==='maternity'
      assert.equal(seat.color,pink?pregnant:s===1?accessible:ordinary)
      assert.equal(Math.round(1000*(seat.to-seat.from)),pink?530:480)
    }
    assert.deepEqual(lineFiveBench(7.86,9.54,s).map(b=>b.color),[priority,priority,priority])
  }
})

test('KORAIL bucket inserts, cloth seats and pressed steel display distinct maternity tints',()=>{
  for(const [line,vehicle] of [...lineOneCars.map(n=>['K1',n]),['K2'],['K3'],['K7'],['Kc'],['Kd'],['Ki'],['Ko']]){
    const f=getTrainSpec(line,vehicle),p=saloonProfile(f)
    assert.equal(places(f,p.count).length,2,line)
    assert.notEqual(seatColour(p,'maternity'),seatColour(p,'regular'))
    assert.notEqual(seatColour(p,'maternity'),seatColour(p,'priority'))
    if(p.trim==='bucket')assert.notEqual(seatColour(p,'priority'),p.seat)
  }
  assert.equal(places(getTrainSpec('Ke'),6).length,2)
})
