// Original MT5 oracle probe: extra chart property constants and scale setter forms.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("chart_extra_constants_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("const.CHART_COMMENT", IntegerToString(CHART_COMMENT));
   W("const.CHART_COLOR_ASK", IntegerToString(CHART_COLOR_ASK));
   W("const.CHART_COLOR_BID", IntegerToString(CHART_COLOR_BID));
   long cid = ChartID();
   ResetLastError();
   string before = ChartGetString(cid, CHART_COMMENT);
   W("comment.before", before + "," + IntegerToString(GetLastError()));
   ResetLastError();
   bool cs = ChartSetString(cid, CHART_COMMENT, "hello");
   W("comment.set", string(cs ? 1 : 0) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string after = ChartGetString(cid, CHART_COMMENT);
   W("comment.after", after + "," + IntegerToString(GetLastError()));
   ChartSetString(cid, CHART_COMMENT, "");

   ResetLastError();
   long s0 = ChartGetInteger(cid, CHART_SCALE);
   W("scale.before", IntegerToString(s0) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   bool s3 = ChartSetInteger(cid, CHART_SCALE, 2);
   W("scale.set3", string(s3 ? 1 : 0) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   long s1 = ChartGetInteger(cid, CHART_SCALE);
   W("scale.after3", IntegerToString(s1) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   bool s4 = ChartSetInteger(cid, CHART_SCALE, 0, 2);
   W("scale.set4", string(s4 ? 1 : 0) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   long s2 = ChartGetInteger(cid, CHART_SCALE);
   W("scale.after4", IntegerToString(s2) + "," + IntegerToString(GetLastError()));
   ChartSetInteger(cid, CHART_SCALE, 4);

   W("done", "1");
   FileClose(g_file);
   Print("CHART_EXTRA_CONSTANTS_PROBE_DONE");
}
