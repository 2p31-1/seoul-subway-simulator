// Images of the scene. The renderer decodes the file itself, so the page
// only needs the size and a load event. Drawing one on a canvas goes through
// an <img> of the native document, which holds the decoded picture.
import {Emitter,Event} from './dom.js'
import {report} from './page.js'

const native=globalThis.native
const clean=url=>String(url).replace(/^https?:\/\/[^/]+/,'').replace(/^\.?\/+/,'').replace(/[?#].*$/,'')
const create=document.createElement

export class Picture extends Emitter{
  width=0
  height=0
  complete=false
  style={}
  #source=''
  #drawn
  get naturalWidth(){return this.width}
  get naturalHeight(){return this.height}
  get src(){return this.#source}
  get path(){return this.#source}
  set src(url){
    this.#source=String(url)
    const size=native.size(clean(url))
    Promise.resolve().then(()=>{
      if(size)[this.width,this.height]=size
      this.complete=!!size
      this.emit(new Event(size?'load':'error'))
    }).catch(report)
  }
  // Asked for by drawImage().
  get __image(){
    if(!this.#drawn){
      this.#drawn=create.call(document,'img')
      this.#drawn.src=this.#source
    }
    return this.#drawn.__image
  }
  async decode(){}
  setAttribute(){}
  getAttribute(){return null}
}
globalThis.Image=globalThis.HTMLImageElement=Picture
document.createElement=name=>name==='img'?new Picture():create.call(document,name)
document.createElementNS=(_,name)=>document.createElement(name)
