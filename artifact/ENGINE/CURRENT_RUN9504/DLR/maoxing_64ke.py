YANG_STEMS=set('甲丙戊庚壬');SOURCE_VOLUMES={7:'課經集一',8:'課經集二',9:'課經集三',10:'課經集四'}
def maoxing(day_stem,heaven_at,earth_under,day_upper,chen_upper):
 if day_stem in YANG_STEMS: init=heaven_at('酉');tx=[init,chen_upper,day_upper]
 else: init=earth_under('酉');tx=[init,day_upper,chen_upper]
 return {'status':'EXECUTABLE_PROFILE_SPECIFIC','profile':'JINGYOU_MAOXING_V1','three_transmissions':tx}
def source_span_for_64ke(volume): return {'work':'六壬大全','volume':volume,'section':SOURCE_VOLUMES.get(volume),'mapping_level':'SOURCE_SPAN'} if volume in SOURCE_VOLUMES else None
def sixtyfour_gate(entries): return {'status':'SOURCE_SPAN_READY_OPERATOR_BODY_PARTIAL','count':len(entries),'full_operator_ready':False}
