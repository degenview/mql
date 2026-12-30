// Original MT5 oracle probe: chart property setters and error states.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

string Esc(string text)
{
   StringReplace(text, "\\", "\\\\");
   StringReplace(text, "\r", "\\r");
   StringReplace(text, "\n", "\\n");
   StringReplace(text, ",", "\\c");
   return text;
}

bool IsBoolId(const int id)
{
   return (id == 1 || id == 2 || id == 4 || id == 6 || (id >= 12 && id <= 19) ||
           id == 34 || id == 35 || id == 37 || (id >= 38 && id <= 40) ||
           id == 44 || id == 46 || id == 48 || id == 56 || id == 118);
}

bool IsColorId(const int id)
{
   return (id >= 21 && id <= 33);
}

void OnStart()
{
   g_file = FileOpen("chart_property_set_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_PROP_SET_OPEN_FAILED ", GetLastError()); return; }

   long cid = ChartID();

   for(int id = 0; id <= 130; id++)
   {
      long current = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      long target = 12345;
      if(IsColorId(id)) target = 1193046;
      else if(IsBoolId(id)) target = (current == 0 ? 1 : 0);
      else if(id == 0) target = 2;
      else if(id == 5) target = 2;
      ResetLastError();
      bool ok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, target);
      int se = GetLastError();
      ResetLastError();
      long got = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      int ge = GetLastError();
      W("SI." + IntegerToString(id),
        "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",ge=" + IntegerToString(ge) + ",t=" + IntegerToString(target) + ",v=" + IntegerToString(got));
   }

   for(int id = 0; id <= 130; id++)
   {
      ResetLastError();
      bool ok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 1.25);
      int se = GetLastError();
      ResetLastError();
      double got = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      int ge = GetLastError();
      W("SD." + IntegerToString(id),
        "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",ge=" + IntegerToString(ge) + ",v=" + DoubleToString(got, 8));
   }

   for(int id = 0; id <= 130; id++)
   {
      ResetLastError();
      bool ok = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)id, "abc");
      int se = GetLastError();
      ResetLastError();
      string got = ChartGetString(cid, (ENUM_CHART_PROPERTY_STRING)id);
      int ge = GetLastError();
      W("SS." + IntegerToString(id),
        "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",ge=" + IntegerToString(ge) + ",v=" + Esc(got));
   }

   // Error cases.
   ResetLastError();
   bool si_bad = ChartSetInteger(12345, (ENUM_CHART_PROPERTY_INTEGER)46, 0, 1);
   W("E.si.badchart", "s=" + IntegerToString(si_bad ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool si_id = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)9999, 0, 1);
   W("E.si.badid", "s=" + IntegerToString(si_id ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool si_win = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)46, 1, 1);
   W("E.si.badwin", "s=" + IntegerToString(si_win ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));

   ResetLastError();
   bool sd_bad = ChartSetDouble(12345, (ENUM_CHART_PROPERTY_DOUBLE)8, 1.5);
   W("E.sd.badchart", "s=" + IntegerToString(sd_bad ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool sd_id = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)9999, 1.5);
   W("E.sd.badid", "s=" + IntegerToString(sd_id ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));

   ResetLastError();
   bool ss_bad = ChartSetString(12345, (ENUM_CHART_PROPERTY_STRING)18, "x");
   W("E.ss.badchart", "s=" + IntegerToString(ss_bad ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool ss_id = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)9999, "x");
   W("E.ss.badid", "s=" + IntegerToString(ss_id ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));

   ResetLastError();
   ChartRedraw(12345);
   W("E.redraw.bad", "e=" + IntegerToString(GetLastError()));
   ResetLastError();
   ChartRedraw(cid);
   W("E.redraw.ok", "e=" + IntegerToString(GetLastError()));

   ResetLastError();
   long gi_bad = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)9999, 0);
   W("E.gi.badid", "e=" + IntegerToString(GetLastError()) + ",v=" + IntegerToString(gi_bad));
   ResetLastError();
   double gd_bad = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)9999, 0);
   W("E.gd.badid", "e=" + IntegerToString(GetLastError()) + ",v=" + DoubleToString(gd_bad, 8));

   W("done", "1");
   FileClose(g_file);
   Print("CHART_PROPERTY_SET_PROBE_DONE");
}
