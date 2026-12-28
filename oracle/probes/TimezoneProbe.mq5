// Original MT5 oracle probe: wall-clock timezone contract across Windows time zones.
int g_file = INVALID_HANDLE;

void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}

void WR(const string name, const long value)
{
   W(name, IntegerToString(value));
}

string StructLine(const MqlDateTime &dt)
{
   return IntegerToString(dt.year) + "." + IntegerToString(dt.mon) + "." + IntegerToString(dt.day)
      + " " + IntegerToString(dt.hour) + ":" + IntegerToString(dt.min) + ":" + IntegerToString(dt.sec)
      + " dow=" + IntegerToString(dt.day_of_week) + " doy=" + IntegerToString(dt.day_of_year);
}

void OnStart()
{
   g_file = FileOpen("timezone_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   datetime tc = TimeCurrent();
   datetime tt = TimeTradeServer();
   datetime tl = TimeLocal();
   datetime tg = TimeGMT();
   WR("tc", (long)tc);
   WR("tt", (long)tt);
   WR("tl", (long)tl);
   WR("tg", (long)tg);
   WR("offset", (long)TimeGMTOffset());
   WR("dst", (long)TimeDaylightSavings());
   W("tc.fmt", TimeToString(tc, 7));
   W("tt.fmt", TimeToString(tt, 7));
   W("tl.fmt", TimeToString(tl, 7));
   W("tg.fmt", TimeToString(tg, 7));
   MqlDateTime st;
   TimeToStruct(tc, st);
   W("tc.struct", StructLine(st));
   TimeToStruct(tl, st);
   W("tl.struct", StructLine(st));
   TimeToStruct(tg, st);
   W("tg.struct", StructLine(st));
   MqlDateTime parts;
   datetime tc_parts = TimeCurrent(parts);
   WR("tc.parts.value", (long)tc_parts);
   W("tc.parts.struct", StructLine(parts));
   datetime tt_parts = TimeTradeServer(parts);
   WR("tt.parts.value", (long)tt_parts);
   W("tt.parts.struct", StructLine(parts));
   datetime tl_parts = TimeLocal(parts);
   WR("tl.parts.value", (long)tl_parts);
   W("tl.parts.struct", StructLine(parts));
   datetime tg_parts = TimeGMT(parts);
   WR("tg.parts.value", (long)tg_parts);
   W("tg.parts.struct", StructLine(parts));
   WR("strtotime.winter", (long)StringToTime("2026.12.23 11:30:59"));
   WR("strtotime.summer", (long)StringToTime("2026.06.23 11:30:59"));
   WR("strtotime.dateonly", (long)StringToTime("2026.12.23"));
   WR("strtotime.timeonly", (long)StringToTime("11:30"));
   WR("strtotime.timeonlysec", (long)StringToTime("11:30:59"));
   WR("strtotime.invalid", (long)StringToTime("not a date"));
   WR("strtotime.short", (long)StringToTime("2026"));
   WR("strtotime.monthonly", (long)StringToTime("2026.12"));
   datetime fixed = D'2026.12.23 11:30:59';
   W("literal.fmt", TimeToString(fixed, 7));
   TimeToStruct(fixed, st);
   W("literal.struct", StructLine(st));
   MqlDateTime made;
   made.year = 2026; made.mon = 12; made.day = 23;
   made.hour = 11; made.min = 30; made.sec = 59;
   made.day_of_week = 0; made.day_of_year = 0;
   WR("structtotime", (long)StructToTime(made));
   MqlDateTime summer;
   summer.year = 2026; summer.mon = 6; summer.day = 23;
   summer.hour = 11; summer.min = 30; summer.sec = 59;
   summer.day_of_week = 0; summer.day_of_year = 0;
   WR("structtotime.summer", (long)StructToTime(summer));
   FileClose(g_file);
   Print("TIMEZONE_PROBE_DONE");
}
