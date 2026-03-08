// NPC events ไม่มีใน open.mp C-API (ยืนยันจาก ompcapi.h → struct NPC_t มีแค่ NPC_Connect)
// callbacks ทั้งหมดในไฟล์นี้เดิมจะไม่ถูกเรียกโดย server เลย — ลบออกเพื่อลด dead code
