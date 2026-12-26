
        #include <normal_fragment_maps>
        if(precipitation.x+precipitation.y>0.){
          // Subtract the two world origins first. Preserve the local
          // fragment displacement even far from the Seoul map origin.
          vec3 displacement=vViewPosition*mat3(viewMatrix);
          vec2 delta=(cameraPosition.xz-coverTrack.xy)-displacement.xz;
          float offset=dot(delta,coverTrack.zw);
          float lateral=dot(delta,vec2(-coverTrack.w,coverTrack.z));
          float sheltered=roofed((cameraPosition.xz-roofTrack.xy)-displacement.xz,roofTrack,coverRoof,skyNear,skyFar,skyHalls);
          if(nextRoof.y>nextRoof.x)sheltered=max(sheltered,roofed((cameraPosition.xz-nextTrack.xy)-displacement.xz,nextTrack,nextRoof,nextNear,nextFar,nextHalls));
          if(inTunnel(displacement))sheltered=1.;
          if(belowRoad(offset,lateral,cameraPosition.y-displacement.y))sheltered=1.;
          float upward=smoothstep(.17,.96,(normal*mat3(viewMatrix)).y);
          float exposed=upward*(1.-sheltered)*WEIGHT;
          #ifdef SEOUL_GROUND_WEATHER
            float dust=groundDust;
            float retention=snowRetention;
          #else
            // Use the ballast and stone texture already sampled by the
            // underlying material. Avoid periodic bands on large surfaces.
            float dust=clamp((diffuseColor.g-.14)*.24,-.045,.08);
            float retention=1.;
          #endif
          // Hollows of a metre or two, with a ragged rim. Water stands in the
          // lowest, and snow goes last from them. Both fade out before a
          // hollow is as small as a pixel.
          vec2 spot=cameraPosition.xz-displacement.xz;
          float near=1.-smoothstep(.3,1.1,max(fwidth(spot.x),fwidth(spot.y)));
          float hollow=.62*coverCloud(spot*.43)+.26*coverCloud(spot*1.31+17.)+.12*coverCloud(spot*4.7+5.);
          float wet=min(precipitation.x,1.)*exposed*clamp(.86+dust*1.7,.43,1.);
          // Ballast, which carries the greatest weights, lets the water through.
          float brim=.74-.13*precipitation.x;
          float pool=near*step(WEIGHT,.75)*min(precipitation.x*4.,1.)*smoothstep(brim,brim+.035,hollow)*
            smoothstep(.985,.998,(normal*mat3(viewMatrix)).y)*(1.-sheltered);
          float snowDepth=min(precipitation.y,1.)*retention*exposed*clamp(.65+dust*1.4+diffuseColor.g*.65,.25,.98);
          // Light snow lies in patches, and heavy snow hides the ground.
          float bare=.86-.62*min(precipitation.y,1.4);
          #ifndef SEOUL_EVEN_SNOW
          snowDepth*=mix(1.,mix(.22,1.,smoothstep(bare-.16,bare+.1,hollow)),near);
          #endif
          snowDepth=mix(snowDepth,upward*(1.-sheltered)*retention*.96,smoothstep(1.,2.,precipitation.y));
          vec3 powder=vec3(.78,.83,.87)*(.84+.21*diffuseColor.g);
          diffuseColor.rgb=mix(diffuseColor.rgb*(1.-wet*.36)*(1.-.42*pool),powder,snowDepth);
          roughnessFactor=mix(mix(roughnessFactor,.22,wet),.06,pool);
          mirrored=.92*pool;
        }
        