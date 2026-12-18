import {host} from './host.ts'

/** Sound is mixed natively. Pass the announcements and door tones through. */
export class RailAudio {
  ready=true
  async init(){}
  event(name:string){host.sound(name)}
  update(){}
  dispose(){}
}
