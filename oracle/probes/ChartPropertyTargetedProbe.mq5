// Original MT5 oracle probe: isolated chart property setters, wrong kinds and boundaries.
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

void Snap(const string tag, const long cid, const int id)
{
   ResetLastError();
   long iv = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
   int ie = GetLastError();
   ResetLastError();
   double dv = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
   int de = GetLastError();
   ResetLastError();
   string sv = ChartGetString(cid, (ENUM_CHART_PROPERTY_STRING)id);
   int se = GetLastError();
   W(tag, "ie=" + IntegerToString(ie) + ",iv=" + IntegerToString(iv) +
           ",de=" + IntegerToString(de) + ",dv=" + DoubleToString(dv, 8) +
           ",se=" + IntegerToString(se) + ",sv=" + Esc(sv));
}

bool IsBoolId(const int id)
{
   return (id == 1 || id == 2 || id == 4 || id == 6 || (id >= 12 && id <= 19) ||
           id == 34 || id == 35 || id == 37 || (id >= 38 && id <= 40) ||
           id == 44 || id == 46 || id == 48 || id == 56 || id == 118);
}

void OnStart()
{
   g_file = FileOpen("chart_property_targeted_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   long cid = ChartID();

   // Integer setters 0..56 with restore.
   for(int id = 0; id <= 56; id++)
   {
      if(id == 3 || id == 8 || id == 9 || id == 11 || id == 20) continue;
      long before = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      long target = 12345;
      if(id >= 21 && id <= 33) target = 1193046;
      else if(IsBoolId(id)) target = (before == 0 ? 1 : 0);
      else if(id == 0) target = 2;
      else if(id == 5) target = 2;
      ResetLastError();
      bool ok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, target);
      int se = GetLastError();
      ResetLastError();
      long after = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      int ae = GetLastError();
      ResetLastError();
      bool backok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, before);
      int bse = GetLastError();
      ResetLastError();
      long back = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      int be = GetLastError();
      W("SI." + IntegerToString(id),
        "b=" + IntegerToString(before) + ",t=" + IntegerToString(target) +
        ",s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",a=" + IntegerToString(after) + ",ae=" + IntegerToString(ae) +
        ",bs=" + IntegerToString(backok ? 1 : 0) + ",bse=" + IntegerToString(bse) +
        ",r=" + IntegerToString(back) + ",re=" + IntegerToString(be));
   }

   // Double properties 3, 8, 9, 11 and wrong-kind integer setter.
   int dids[] = {3, 8, 9, 11};
   for(int i = 0; i < ArraySize(dids); i++)
   {
      int id = dids[i];
      double before = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      double target = 25.0;
      if(id == 8 || id == 9) target = 1.25;
      ResetLastError();
      bool ok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, target);
      int se = GetLastError();
      ResetLastError();
      double after = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      int ae = GetLastError();
      ResetLastError();
      bool backok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, before);
      int bse = GetLastError();
      ResetLastError();
      double back = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      int be = GetLastError();
      W("SD." + IntegerToString(id),
        "b=" + DoubleToString(before, 8) + ",t=" + DoubleToString(target, 8) +
        ",s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",a=" + DoubleToString(after, 8) + ",ae=" + IntegerToString(ae) +
        ",bs=" + IntegerToString(backok ? 1 : 0) + ",bse=" + IntegerToString(bse) +
        ",r=" + DoubleToString(back, 8) + ",re=" + IntegerToString(be));

      ResetLastError();
      bool iok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, 12345);
      int ise = GetLastError();
      ResetLastError();
      double iafter = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      int iae = GetLastError();
      W("SDI." + IntegerToString(id),
        "s=" + IntegerToString(iok ? 1 : 0) + ",se=" + IntegerToString(ise) +
        ",a=" + DoubleToString(iafter, 8) + ",ae=" + IntegerToString(iae));
   }

   // String property 20 (CHART_COMMENT) and wrong-kind setters.
   Snap("SC.20.before", cid, 20);
   ResetLastError();
   bool s20 = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)20, "abc");
   int s20e = GetLastError();
   W("SC.20.set", "s=" + IntegerToString(s20 ? 1 : 0) + ",se=" + IntegerToString(s20e));
   Snap("SC.20.after", cid, 20);
   ResetLastError();
   bool s20r = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)20, "");
   int s20re = GetLastError();
   W("SC.20.back", "s=" + IntegerToString(s20r ? 1 : 0) + ",se=" + IntegerToString(s20re));
   Snap("SC.20.restored", cid, 20);

   ResetLastError();
   bool i20 = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)20, 0, 12345);
   int i20e = GetLastError();
   W("SC.20.int", "s=" + IntegerToString(i20 ? 1 : 0) + ",se=" + IntegerToString(i20e));
   Snap("SC.20.int.after", cid, 20);

   ResetLastError();
   bool d20 = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)20, 1.25);
   int d20e = GetLastError();
   W("SC.20.dbl", "s=" + IntegerToString(d20 ? 1 : 0) + ",se=" + IntegerToString(d20e));
   Snap("SC.20.dbl.after", cid, 20);

   ResetLastError();
   bool s1 = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)1, "xyz");
   int s1e = GetLastError();
   W("SX.int1.str", "s=" + IntegerToString(s1 ? 1 : 0) + ",se=" + IntegerToString(s1e));
   Snap("SX.int1.after", cid, 1);

   // Read-only / computed properties.
   int rid[] = {57, 100, 101, 102, 104, 105, 106, 110, 111};
   for(int i = 0; i < ArraySize(rid); i++)
   {
      int id = rid[i];
      Snap("RO." + IntegerToString(id) + ".before", cid, id);
      ResetLastError();
      bool ok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, 12345);
      int se = GetLastError();
      ResetLastError();
      bool dok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 1.25);
      int dse = GetLastError();
      W("RO." + IntegerToString(id) + ".set",
        "is=" + IntegerToString(ok ? 1 : 0) + ",ise=" + IntegerToString(se) +
        ",ds=" + IntegerToString(dok ? 1 : 0) + ",dse=" + IntegerToString(dse));
      Snap("RO." + IntegerToString(id) + ".after", cid, id);
   }
   int rd[] = {108, 109};
   for(int i = 0; i < ArraySize(rd); i++)
   {
      int id = rd[i];
      Snap("RD." + IntegerToString(id) + ".before", cid, id);
      ResetLastError();
      bool ok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 1.25);
      int se = GetLastError();
      ResetLastError();
      bool iok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, 12345);
      int ise = GetLastError();
      W("RD." + IntegerToString(id) + ".set",
        "ds=" + IntegerToString(ok ? 1 : 0) + ",dse=" + IntegerToString(se) +
        ",is=" + IntegerToString(iok ? 1 : 0) + ",ise=" + IntegerToString(ise));
      Snap("RD." + IntegerToString(id) + ".after", cid, id);
   }

   // Boundary/invalid IDs and read-only string IDs.
   int bid[] = {58, 99, 112, 113, 114, 115, 116, 117, 118, 119, -1};
   for(int i = 0; i < ArraySize(bid); i++)
   {
      int id = bid[i];
      Snap("B." + IntegerToString(id) + ".before", cid, id);
      ResetLastError();
      bool ok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0, 12345);
      int se = GetLastError();
      ResetLastError();
      bool dok = ChartSetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 1.25);
      int dse = GetLastError();
      ResetLastError();
      bool sok = ChartSetString(cid, (ENUM_CHART_PROPERTY_STRING)id, "xyz");
      int sse = GetLastError();
      W("B." + IntegerToString(id) + ".set",
        "is=" + IntegerToString(ok ? 1 : 0) + ",ise=" + IntegerToString(se) +
        ",ds=" + IntegerToString(dok ? 1 : 0) + ",dse=" + IntegerToString(dse) +
        ",ss=" + IntegerToString(sok ? 1 : 0) + ",sse=" + IntegerToString(sse));
      Snap("B." + IntegerToString(id) + ".after", cid, id);
   }

   // Height at the end (may resize the chart window).
   Snap("H.107.before", cid, 107);
   ResetLastError();
   bool hok = ChartSetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)107, 0, 600);
   int hse = GetLastError();
   W("H.107.set", "s=" + IntegerToString(hok ? 1 : 0) + ",se=" + IntegerToString(hse));
   Snap("H.107.after", cid, 107);

   W("done", "1");
   FileClose(g_file);
   Print("CHART_PROPERTY_TARGETED_PROBE_DONE");
}
