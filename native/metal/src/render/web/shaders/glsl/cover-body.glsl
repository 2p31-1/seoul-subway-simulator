
        #include <normal_fragment_maps>
        if(precipitation.x+precipitation.y>0.){
          // Subtract the two world origins first. Preserve the local
          // fragment displacement even far from the Seoul map origin.
          vec3 displacement=vViewPosition*mat3(viewMatrix);
          vec2 delta=(cameraPosition.xz-coverTrack.xy)-displacement.xz;
          float offset=dot(delta,coverTrack.zw);
          float lateral=dot(delta,vec2(-coverTrack.w,coverTrack.z));
          float sheltered=smoothstep(coverRoof.x-2.,coverRoof.x,offset)*
            (1.-smoothstep(coverRoof.y,coverRoof.y+2.,offset))*(1.-smoothstep(coverRoof.z-1.,coverRoof.z+1.,abs(lateral)));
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
          float wet=precipitation.x*exposed*clamp(.86+dust*1.7,.43,1.);
          float snowDepth=precipitation.y*retention*exposed*clamp(.65+dust*1.4+diffuseColor.g*.65,.25,.98);
          vec3 powder=vec3(.78,.83,.87)*(.84+.21*diffuseColor.g);
          diffuseColor.rgb=mix(diffuseColor.rgb*(1.-wet*.36),powder,snowDepth);
          roughnessFactor=mix(roughnessFactor,.22,wet);
        }
        