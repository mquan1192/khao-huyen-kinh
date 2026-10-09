def prompt_plan(missing):
 labels={'birth_datetime':'ngày giờ sinh','timezone':'múi giờ','birth_place_or_calendar_profile':'nơi sinh hoặc profile lịch','question':'câu hỏi cụ thể','sitting_bearing':'hướng tọa','facing_bearing':'hướng nhà','action_type':'loại việc','date_start':'ngày bắt đầu','date_end':'ngày kết thúc','dataset_type':'loại dữ liệu','rows':'dữ liệu','provenance':'nguồn dữ liệu'}
 return [{'field':x,'ask':labels.get(x,x)} for x in missing[:4]]
