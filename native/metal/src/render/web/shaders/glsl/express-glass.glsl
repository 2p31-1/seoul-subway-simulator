  float part=vPart.w;
  float hole=1.;
  float shade=0.;
  if(part<10.5)hole=powerGlass(vPlace,vPlace.z+11.35);
  else if(part<13.5)hole=trailerGlass(vPlace,part>11.5&&part<12.5?1.:part>12.5?2.:0.);
  else hole=doorGlass(vPlace,0.);
  if(hole>.004)discard;
  // 창 둘레의 검은 고무와 인쇄 띠
  float clearLamp=part<10.5&&lampEye(vPlace,vPlace.z+11.35)<.004?1.:0.;
  float rim=clearLamp>.5?.016:part<10.5?.044:part<13.5?.020:.034;
  float edge=1.-smoothstep(rim-.004,rim+.004,-hole);
  if(clearLamp>.5)edge*=.8;
  diffuseColor.rgb=vec3(.006,.007,.008);
  float density=mix((part<10.5?.38:part<13.5?.62:.78),.05,clearLamp);
