STEMS = {
 '甲':('WOOD','YANG'),'乙':('WOOD','YIN'),'丙':('FIRE','YANG'),'丁':('FIRE','YIN'),
 '戊':('EARTH','YANG'),'己':('EARTH','YIN'),'庚':('METAL','YANG'),'辛':('METAL','YIN'),
 '壬':('WATER','YANG'),'癸':('WATER','YIN')}
GEN={'WOOD':'FIRE','FIRE':'EARTH','EARTH':'METAL','METAL':'WATER','WATER':'WOOD'}
CTRL={'WOOD':'EARTH','EARTH':'WATER','WATER':'FIRE','FIRE':'METAL','METAL':'WOOD'}

def ten_god(day_stem, other_stem):
    if day_stem not in STEMS or other_stem not in STEMS: raise ValueError('unknown stem')
    de,dy=STEMS[day_stem]; oe,oy=STEMS[other_stem]; same=(dy==oy)
    if de==oe: return '比肩' if same else '劫財'
    if GEN[de]==oe: return '食神' if same else '傷官'
    if CTRL[de]==oe: return '偏財' if same else '正財'
    if CTRL[oe]==de: return '七殺' if same else '正官'
    if GEN[oe]==de: return '偏印' if same else '正印'
    raise RuntimeError('relation unresolved')

def map_stems(day_stem, stems):
    return tuple((s,ten_god(day_stem,s)) for s in stems)
