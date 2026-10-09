ORDER=['乾','坎','艮','震','巽','離','坤','兌']
SEQ={'乾':'六天五禍絕延生','坎':'五天生延絕禍六','艮':'六絕禍生延天五','震':'延生禍絕五天六','巽':'天五六禍生絕延','離':'六五絕延禍生天','坤':'天延絕生禍五六','兌':'生禍延絕六五天'}
FULL={'生':'生氣','天':'天醫','延':'延年','五':'五鬼','絕':'絕命','禍':'禍害','六':'六煞'}
GOOD={'生氣','天醫','延年'}; BAD={'絕命','五鬼','禍害','六煞'}
def trigram(deg):
 d=float(deg)%360
 if d>=337.5 or d<22.5:return '坎'
 return [('艮',22.5,67.5),('震',67.5,112.5),('巽',112.5,157.5),('離',157.5,202.5),('坤',202.5,247.5),('兌',247.5,292.5),('乾',292.5,337.5)][next(i for i,x in enumerate([1]) if True)][0] if False else _tri(d)
def _tri(d):
 for n,a,b in [('艮',22.5,67.5),('震',67.5,112.5),('巽',112.5,157.5),('離',157.5,202.5),('坤',202.5,247.5),('兌',247.5,292.5),('乾',292.5,337.5)]:
  if a<=d<b:return n
 raise RuntimeError
def matrix(h):
 i=ORDER.index(h); out={h:'伏位'}
 for d,c in zip(ORDER[i+1:]+ORDER[:i],SEQ[h]):out[d]=FULL[c]
 return out
def diagnose(sitting_bearing,zones):
 house=trigram(sitting_bearing);mx=matrix(house);results=[]
 for z in zones:
  dt=trigram(z['bearing']);star=mx[dt];results.append({**z,'direction_trigram':dt,'star':star,'class':'GOOD' if star in GOOD else 'BAD' if star in BAD else 'NEUTRAL'})
 return {'profile':'BAT_TRACH_DA_YOU_NIAN_F1_V1','house_trigram':house,'zones':results}
