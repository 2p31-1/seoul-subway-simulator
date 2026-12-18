/** Requests from the page to the application. In a browser, where the same
 * bundle serves as the reference for the layout tests, they go nowhere. */
export type Host={
  camera:(what:string,a?:string|number,b?:string|number)=>void
  sound:(event:string)=>void
  settings:()=>void
}
const none=()=>{}
export const host:Host=(globalThis as {__metalHost?:Host}).__metalHost??{camera:none,sound:none,settings:none}
