import {touchScreen} from '../touch-hud.ts'

// Phone browsers other than iOS can drop their address bar while driving. On
// iPad a downward swipe leaves fullscreen, which is also how the brake is pulled.
const apple=/iP(ad|hone|od)/.test(navigator.userAgent)||navigator.platform==='MacIntel'&&navigator.maxTouchPoints>1
let entered=false,declined=false

/** Call while handling the tap that starts a trip. */
export function enterFullscreen(){
  if(apple||declined||!touchScreen()||!document.fullscreenEnabled||document.fullscreenElement)return
  document.documentElement.requestFullscreen({navigationUI:'hide'}).then(()=>{entered=true},()=>{})
}
export function leaveFullscreen(){
  if(!entered||!document.fullscreenElement)return
  entered=false
  void document.exitFullscreen().catch(()=>{})
}
document.addEventListener('fullscreenchange',()=>{
  // Respect someone who closed it during a trip for the rest of the visit.
  if(!document.fullscreenElement&&entered){entered=false;declined=true}
})
