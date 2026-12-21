import {clamp} from '../lines.ts'
import type {TrainSpec} from '../train/fleet.ts'

export type CarBrake={motor:boolean;bc:number;mr:number;regen:number}

// Representative formations in lead-to-rear order. Not fleet telemetry.
export function formation(train:TrainSpec){
  switch(train.count){
    case 10:return train.code==='K4'?'TMMTMMTMMT':'TMMTMTTMMT'
    case 8:return 'TMMTTMMT'
    case 6:return 'TMMTMT'
    case 4:return 'TMMT'
    default:return 'M'.repeat(train.count)
  }
}

/** The compressors stand on the ends, and in the middle of ten cars. */
export const compressorCar=(count:number,i:number)=>i===0||i===count-1||count===10&&i===5

/** Normalised braking effort; both air pressures are in kPa. */
export class BrakeBlend {
  readonly cars:CarBrake[]
  cutOut=false
  regen=0
  air=0
  // One governor starts and stops all compressors of the train. They stand
  // still without the overhead supply.
  compressor=false
  private motorShare:number
  private charging=false

  constructor(train:TrainSpec){
    this.cars=Array.from(formation(train),role=>({motor:role==='M',bc:0,mr:900,regen:0}))
    this.motorShare=this.cars.filter(car=>car.motor).length/this.cars.length
  }

  update(dt:number,demand:number,kmh:number,emergency:boolean,supplied:boolean){
    // KSR2014A097 gives an example of fading from 11 to 4 km/h.
    // Motor cars take a share of the trailers' effort before air fills in.
    const fade=this.cutOut||!supplied||emergency?0:clamp((kmh-4)/7,0,1)
    const electric=Math.min(1,demand*.8/this.motorShare)*fade
    const regen=electric*this.motorShare
    const air=demand-regen
    this.compressor=this.charging&&supplied
    if(!this.charging&&!emergency&&regen===this.regen&&air===this.air&&this.cars[0].bc<=360)return
    this.regen=regen
    this.air=air
    const motorAir=Math.max(0,demand-electric)
    const trailerAir=this.motorShare===1?0:(air-motorAir*this.motorShare)/(1-this.motorShare)
    let lowest=900
    for(const car of this.cars){
      const pressure=emergency?440:360*(car.motor?motorAir:trailerAir)
      const draw=Math.max(0,pressure-car.bc)*.1
      car.bc=pressure
      car.regen=car.motor?electric:0
      car.mr=clamp(car.mr-draw+(this.charging&&supplied?dt*3:0),810,900)
      lowest=Math.min(lowest,car.mr)
    }
    this.charging=lowest<(this.charging?900:850)
    this.compressor=this.charging&&supplied
  }
}
