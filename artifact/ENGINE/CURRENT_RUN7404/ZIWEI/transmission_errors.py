"""Run7404: classify transmission-error morphology; never auto-correct canonical reading."""
CATS=('GRAPHIC_SIMILARITY','ORDER_SWAP','OMISSION','INTERPOLATION','TABLE_COLUMN_DRIFT','COPYIST_NORMALIZATION','EDITORIAL_CORRECTION','UNKNOWN')
def classify(a,b,context=None):
 if a==b:return None
 context=context or {}
 if sorted(a)==sorted(b) and len(a)==len(b):return 'ORDER_SWAP'
 if a in b or b in a:return 'OMISSION'
 if context.get('table_neighbor_shift'):return 'TABLE_COLUMN_DRIFT'
 if context.get('editor_note'):return 'EDITORIAL_CORRECTION'
 return 'UNKNOWN'
def auto_correct(*_):return False
