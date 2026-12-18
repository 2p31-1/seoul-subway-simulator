// node native/metal/js/game/build.mjs <directory>: write game.js, one classic
// script with the web page and its game code for JavaScriptCore.
import {fileURLToPath} from 'node:url'
import {rolldown} from 'rolldown'
import {define,nativePage} from './plugin.mjs'

export async function build(output){
  const bundle=await rolldown({
    input:fileURLToPath(new URL('index.js',import.meta.url)),
    platform:'browser',
    plugins:[nativePage()],
    transform:{define,target:'es2022'},
    onLog(level,log,next){if(log.code!=='EVAL')next(level,log)}
  })
  try{
    const {output:[chunk]}=await bundle[output?'write':'generate']({
      // page.js must run before any web module reads the environment.
      format:'iife',codeSplitting:false,strictExecutionOrder:true,minify:false,
      ...output&&{file:output+'/game.js'}
    })
    return chunk.code
  }finally{await bundle.close()}
}
if(process.argv[1]===fileURLToPath(import.meta.url)){
  if(!process.argv[2])throw Error('사용법: node build.mjs <출력 폴더>')
  await build(process.argv[2])
}
