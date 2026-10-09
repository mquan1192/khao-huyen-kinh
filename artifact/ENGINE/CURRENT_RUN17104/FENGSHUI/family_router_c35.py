PROFILES={
 'ZHAIJING_ROUTE_LITERAL': {'family':'宅經宅法','work':'宅經','witness':'WIKISOURCE_TRANSCRIPTION','operator_scope':'LITERAL_INVENTORY_ONLY'},
 'XIEJI_24SHAN_V1': {'family':'協紀方位','work':'欽定協紀辨方書','witness':'四庫全書本卷02_WIKISOURCE','operator_scope':'24_SHAN_DIRECTIONAL_PROFILE'},
}
def profile(name): return PROFILES.get(name)
def compatible(a,b):
 pa,pb=profile(a),profile(b)
 return bool(pa and pb and pa['family']==pb['family'] and pa['work']==pb['work'])
def generic_engine_allowed(): return False
