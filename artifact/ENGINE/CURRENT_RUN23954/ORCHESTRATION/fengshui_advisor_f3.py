def build(diagnosis,countermeasures,conflicts=None):
 if not diagnosis:return {'state':'BLOCKED_NO_DIAGNOSIS'}
 return {'state':'BOUNDED_FENGSHUI_ADVISORY','diagnosis':diagnosis,'countermeasures':countermeasures,'conflicts':conflicts or [],'traditional_only':True,'guaranteed_outcomes':False,'unsupported_families':['SAN_HE','SAN_YUAN_XUAN_KONG']}
