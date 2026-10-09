DIRECT_VOLUMES={7:'課經集一',8:'課經集二',9:'課經/畢法傳本',10:'課經集四',11:'畢法賦上',12:'畢法賦下'}
def witness_span(volume):
    if volume not in DIRECT_VOLUMES: return None
    return {'work':'六壬大全','volume':volume,'section':DIRECT_VOLUMES[volume],'witness_level':'DIRECT_DIGITAL_TEXT'}
def operator_candidate(volume,has_rule_body):
    return {'state':'RULE_BODY_CANDIDATE' if witness_span(volume) and has_rule_body else 'SOURCE_SPAN_ONLY','span':witness_span(volume)}
def universal_64ke_ready(): return False
def universal_100bifa_ready(): return False
