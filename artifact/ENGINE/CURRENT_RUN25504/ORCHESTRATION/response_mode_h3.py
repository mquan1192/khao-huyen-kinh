def render(payload,mode='CONCISE'):
 if mode not in {'CONCISE','AUDIT'}:return {'state':'UNSUPPORTED_MODE'}
 base={'state':'READY','mode':mode,'conclusion':payload.get('conclusion'),'actions':payload.get('actions',[]),'risks':payload.get('risks',[])}
 if mode=='AUDIT':base.update({'methods':payload.get('methods',[]),'provenance':payload.get('provenance',[]),'conflicts':payload.get('conflicts',[]),'uncertainty':payload.get('uncertainty')})
 return base
