// Original MT5 oracle probe 3: arrow-code property applicability across object types.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("chart_property_probe3.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   int types[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                  20, 21, 22, 23, 24, 25, 26, 31, 32, 100, 101, 102, 103, 104, 105, 106,
                  107, 108, 109, 110};
   for(int i = 0; i < ArraySize(types); i++)
   {
      int type = types[i];
      string name = "CR_" + IntegerToString(type);
      if(!ObjectCreate(0, name, (ENUM_OBJECT)type, 0, D'2026.01.02 00:00', 1.07))
         continue;
      ResetLastError();
      long v = ObjectGetInteger(0, name, OBJPROP_ARROWCODE, 0);
      int e = GetLastError();
      ResetLastError();
      bool set = ObjectSetInteger(0, name, OBJPROP_ARROWCODE, 0, 7);
      int se = GetLastError();
      ResetLastError();
      long v2 = ObjectGetInteger(0, name, OBJPROP_ARROWCODE, 0);
      int e2 = GetLastError();
      W("arrow." + IntegerToString(type),
        "g=" + IntegerToString(v) + ",e=" + IntegerToString(e) +
        ",s=" + IntegerToString(set ? 1 : 0) + ",se=" + IntegerToString(se) +
        ",g2=" + IntegerToString(v2) + ",e2=" + IntegerToString(e2));
      ObjectsDeleteAll(0, "CR_");
   }
   FileClose(g_file);
   Print("CHART_PROPERTY_PROBE3_DONE");
}
