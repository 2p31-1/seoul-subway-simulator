import {SphereGeometry} from 'three'
import type {Batch} from '../geometry.ts'

// Round lamps on brackets at 인천시청 and 문학경기장 (#29097, #29110). Their
// size, about 28 cm, is an estimate from the posts beside them.
const ball=new SphereGeometry(.5,12,8)
export const globe=(b:Batch,d:number,x:number,y:number,r=.14)=>
  b.place(ball,'lamp',d,x,y,r*2,r*2,r*2,0xfff6e6)
