// Original MT5 oracle probe 3: low-year/packed StringToTime and StructToTime fields.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void P(const string key, const string text) { W(key, IntegerToString((long)StringToTime(text))); }
void S(const string key, const int year, const int mon, const int day, const int hour, const int minute, const int second)
{
   MqlDateTime dt;
   dt.year = year;
   dt.mon = mon;
   dt.day = day;
   dt.hour = hour;
   dt.min = minute;
   dt.sec = second;
   dt.day_of_week = 0;
   dt.day_of_year = 0;
   W(key, IntegerToString((long)StructToTime(dt)));
}
void OnStart()
{
   g_file = FileOpen("string_time_probe3.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("local", IntegerToString((long)TimeLocal()));
   P("p.1601.01.01", "1601.01.01");
   P("p.1601.01.02", "1601.01.02");
   P("p.1601.02.01", "1601.02.01");
   P("p.1601.01.31", "1601.01.31");
   P("p.1601.02.15", "1601.02.15");
   P("p.1601.06.15", "1601.06.15");
   P("p.1601.12.31", "1601.12.31");
   P("p.1600.01.01", "1600.01.01");
   P("p.1602.01.01", "1602.01.01");
   P("p.1500.06.15", "1500.06.15");
   P("p.0000.01.01", "0000.01.01");
   P("p.0000.01.02", "0000.01.02");
   P("p.0000.02.01", "0000.02.01");
   P("p.0000.06.15", "0000.06.15");
   P("p.0001.06.15", "0001.06.15");
   P("p.0002.06.15", "0002.06.15");
   P("p.1900.01.01", "1900.01.01");
   P("p.1968.01.01", "1968.01.01");
   P("p.1969.01.01", "1969.01.01");
   P("p.20261223", "20261223");
   P("p.2026122300", "2026122300");
   P("p.2026122301", "2026122301");
   P("p.2026122399", "2026122399");
   P("p.20261223000000", "20261223000000");
   P("p.20261223113059", "20261223113059");
   P("p.20251223113059", "20251223113059");
   P("p.20241223113059", "20241223113059");
   P("p.00000101000000", "00000101000000");
   P("p.00010101000000", "00010101000000");
   P("p.202612231", "202612231");
   P("p.2026122311", "2026122311");
   P("p.20261223113", "20261223113");
   P("p.12345678", "12345678");
   P("p.87654321", "87654321");
   S("s.1601.01.01", 1601, 1, 1, 0, 0, 0);
   S("s.1601.06.15", 1601, 6, 15, 0, 0, 0);
   S("s.1601.12.31", 1601, 12, 31, 0, 0, 0);
   S("s.0000.01.01", 0, 1, 1, 0, 0, 0);
   S("s.0000.06.15", 0, 6, 15, 0, 0, 0);
   S("s.0002.01.01", 2, 1, 1, 0, 0, 0);
   S("s.1900.01.01", 1900, 1, 1, 0, 0, 0);
   S("s.1968.01.01", 1968, 1, 1, 0, 0, 0);
   S("s.1969.01.01", 1969, 1, 1, 0, 0, 0);
   S("s.2026.12.23", 2026, 12, 23, 11, 30, 59);
   FileClose(g_file);
   Print("STRING_TIME_PROBE3_DONE");
}
