SECT=[('坎',337.5,360),('坎',0,22.5),('艮',22.5,67.5),('震',67.5,112.5),('巽',112.5,157.5),('離',157.5,202.5),('坤',202.5,247.5),('兌',247.5,292.5),('乾',292.5,337.5)]
def trigram_for_bearing(deg):
 d=float(deg)%360
 for name,a,b in SECT:
  if a<=d<b:return name
 raise RuntimeError
def envelope(deg):return {'trigram':trigram_for_bearing(deg),'bearing':float(deg)%360,'claim_class':'COMPUTATIONAL_MAPPING'}
