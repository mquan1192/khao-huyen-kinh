ROUTES={
'general':['命宮','身主','三方','福德','family'],
'career':['官祿','遷移','財帛','福德','命宮'],
'wealth':['財帛','官祿','福德','命宮'],
'relationship':['夫妻','命宮','福德'],
'family':['父母','夫妻','子女','命宮'],
'wellbeing':['福德','疾厄','命宮'],
}
def route_focus(intent:str):
    k=(intent or 'general').strip().lower()
    if k not in ROUTES:return {'status':'UNSUPPORTED_INTENT','intent':k,'palaces':[]}
    return {'status':'ROUTED','intent':k,'palaces':ROUTES[k],
            'epistemic_class':'FORMAL_MODEL','traditional_identity_claim':False}
