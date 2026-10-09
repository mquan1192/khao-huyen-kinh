F={'BAT_TRACH':'BAT_TRACH_DA_YOU_NIAN','FORM':'LUAN_TOU_FORM','24SHAN':'XIEJI_24SHAN'}
def route(family):
 k=str(family).upper()
 if k in F:return {'state':'ROUTED','profile':F[k]}
 if k in {'SAN_HE','XUAN_KONG','SAN_YUAN'}:return {'state':'BLOCKED_BY_PROFILE_BODY','profile':None}
 return {'state':'UNSUPPORTED_FAMILY','profile':None}
