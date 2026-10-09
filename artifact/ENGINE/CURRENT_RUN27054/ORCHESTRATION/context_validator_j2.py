VALID_PROV={'USER_SUPPLIED_EXPLICIT','VERIFIED_UPSTREAM_CALENDAR'}
BR=set('子丑寅卯辰巳午未申酉戌亥')
def validate_person(p):
 if not p:return {'state':'MISSING_PERSON_CONTEXT'}
 gz=p.get('benming_ganzhi','');prov=p.get('benming_provenance')
 if len(gz)!=2 or prov not in VALID_PROV:return {'state':'INVALID_OR_UNVERIFIED_PERSON_CONTEXT'}
 return {'state':'READY','benming_ganzhi':gz,'provenance':prov}
def validate_site(site):
 if not site:return {'state':'NO_SITE_CONTEXT'}
 s=site.get('sitting_branch');f=site.get('facing_branch')
 if s not in BR or (f is not None and f not in BR):return {'state':'UNSUPPORTED_SITE_ORIENTATION','scope':'EARTHLY_BRANCH_SUBSET_ONLY_J2'}
 if not site.get('orientation_provenance'):return {'state':'UNVERIFIED_SITE_ORIENTATION'}
 return {'state':'READY','sitting_branch':s,'facing_branch':f,'provenance':site['orientation_provenance']}
