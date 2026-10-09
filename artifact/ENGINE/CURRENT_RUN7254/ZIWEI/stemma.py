"""Run7254: conservative witness relation graph."""
from dataclasses import dataclass
ALLOWED=('SAME_WORK_INSTANCE','EXPLICIT_REPRINT_OF','TEXTUAL_OVERLAP','POSSIBLE_RELATION','NO_ASSERTION')
@dataclass(frozen=True)
class Edge:
 a:str;b:str;relation:str;evidence:str;confidence:str

def edge(a,b,relation,evidence,confidence='LOW'):
 if relation not in ALLOWED:raise ValueError('bad relation')
 if relation in ('EXPLICIT_REPRINT_OF','SAME_WORK_INSTANCE') and not evidence:raise ValueError('strong relation requires evidence')
 return Edge(a,b,relation,evidence,confidence)
def implies_descent(e):return e.relation=='EXPLICIT_REPRINT_OF'
