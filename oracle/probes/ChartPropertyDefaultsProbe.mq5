// Original MT5 oracle probe: chart property defaults, getters and error states.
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

void OnStart()
{
   g_file = FileOpen("chart_property_defaults_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_PROP_DEFAULTS_OPEN_FAILED ", GetLastError()); return; }

   long cid = ChartID();
   W("meta.id_kind", (cid == 0 ? "zero" : "nonzero"));
   W("meta.symbol", Symbol());
   W("meta.period", IntegerToString(Period()));

   for(int id = 0; id <= 130; id++)
   {
      ResetLastError();
      long iv = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      int ie = GetLastError();
      W("GI." + IntegerToString(id), "e=" + IntegerToString(ie) + ",v=" + IntegerToString(iv));

      ResetLastError();
      double dv = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      int de = GetLastError();
      W("GD." + IntegerToString(id), "e=" + IntegerToString(de) + ",v=" + DoubleToString(dv, 8));

      ResetLastError();
      string sv = ChartGetString(cid, (ENUM_CHART_PROPERTY_STRING)id);
      int se = GetLastError();
      W("GS." + IntegerToString(id), "e=" + IntegerToString(se) + ",v=" + Esc(sv));

      ResetLastError();
      long iv1 = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, 1);
      int ie1 = GetLastError();
      W("GI1." + IntegerToString(id), "e=" + IntegerToString(ie1) + ",v=" + IntegerToString(iv1));

      ResetLastError();
      double dv1 = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, 1);
      int de1 = GetLastError();
      W("GD1." + IntegerToString(id), "e=" + IntegerToString(de1) + ",v=" + DoubleToString(dv1, 8));
   }

   int sample[] = {0, 1, 4, 5, 8, 18, 46, 100, 101, 108, 109, 118};
   for(int i = 0; i < ArraySize(sample); i++)
   {
      int id = sample[i];
      ResetLastError();
      long z = ChartGetInteger(0, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      W("GIZ." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + IntegerToString(z));

      ResetLastError();
      long bad = ChartGetInteger(12345, (ENUM_CHART_PROPERTY_INTEGER)id, 0);
      W("GIB." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + IntegerToString(bad));

      ResetLastError();
      double badd = ChartGetDouble(12345, (ENUM_CHART_PROPERTY_DOUBLE)id, 0);
      W("GDB." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + DoubleToString(badd, 8));

      ResetLastError();
      string bads = ChartGetString(12345, (ENUM_CHART_PROPERTY_STRING)id);
      W("GSB." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + Esc(bads));

      ResetLastError();
      long neg = ChartGetInteger(cid, (ENUM_CHART_PROPERTY_INTEGER)id, -1);
      W("GIN." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + IntegerToString(neg));

      ResetLastError();
      double negd = ChartGetDouble(cid, (ENUM_CHART_PROPERTY_DOUBLE)id, -1);
      W("GDN." + IntegerToString(id), "e=" + IntegerToString(GetLastError()) + ",v=" + DoubleToString(negd, 8));
   }

   W("done", "1");
   FileClose(g_file);
   Print("CHART_PROPERTY_DEFAULTS_PROBE_DONE");
}
