def explain(row):
 return {'date':row['date'],'action':row['action'],'decision':('STRICT_DATE_HOUR' if row['strict_date_hour'] else ('STRICT_DATE_HOUR_REVIEW' if row['strict_date'] else 'REVIEW_OR_REJECT')),'trace':[
  {'layer':'calendar','profile':row['generic']['profile'] if 'profile' in row['generic'] else 'MODERN_VIETNAM_FUTURE_DATE_XJBF_V0_10_DEV','class':'COMPUTATIONAL+TRADITIONAL_RULE'},
  {'layer':'action','source_section':row['generic']['action_state'].get('source_section'),'class':'TRADITIONAL_RULE'},
  {'layer':'person_site','profile':row['compatibility']['profile'],'class':'TRADITIONAL_PROFILE_SPECIFIC'},
  {'layer':'hour','state':row['hour_resolution']['selection_state'],'claim':row['hour_resolution']['claim'],'class':'TRADITIONAL_SUBSET_OR_FORMAL_BOUNDED_FALLBACK'},
  {'layer':'user_constraints','class':'FORMAL_MODEL'}],
 'review_reasons':row['review_reasons'],'warnings':['No empirical prediction claim.','Historical calendar is separate.','User constraints are not traditional rules.']}
