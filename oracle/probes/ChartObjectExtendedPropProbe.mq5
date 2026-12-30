// Original MT5 oracle probe: applicability/defaults of extended object properties.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

int CreateForType(const string name, const int type)
{
   datetime t0 = D'2026.01.02 00:00';
   datetime t1 = D'2026.01.02 01:00';
   datetime t2 = D'2026.01.02 02:00';
   double p0 = 1.0700, p1 = 1.0710, p2 = 1.0720;
   if(ObjectCreate(0, name, (ENUM_OBJECT)type, 0, t0, p0, t1, p1, t2, p2))
      return 3;
   ResetLastError();
   if(ObjectCreate(0, name, (ENUM_OBJECT)type, 0, t0, p0))
      return 1;
   return 0;
}

void OnStart()
{
   g_file = FileOpen("chart_object_extended_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_EXT_OPEN_FAILED ", GetLastError()); return; }

   int types[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                  20, 21, 22, 23, 24, 25, 26, 31, 32, 100, 101, 102, 103, 104, 105, 106,
                  107, 108, 109, 110};
   int props[] = {1005, 1016, 1022, 1033, 1034, 1036};
   for(int ti = 0; ti < ArraySize(types); ti++)
   {
      int type = types[ti];
      string name = "EX_" + IntegerToString(type);
      if(CreateForType(name, type) == 0)
         continue;
      for(int pi = 0; pi < ArraySize(props); pi++)
      {
         int prop = props[pi];
         ResetLastError();
         long v = ObjectGetInteger(0, name, (ENUM_OBJECT_PROPERTY_INTEGER)prop, 0);
         int e = GetLastError();
         W("P." + IntegerToString(type) + "." + IntegerToString(prop),
           "e=" + IntegerToString(e) + ",v=" + IntegerToString(v));
      }
      ObjectsDeleteAll(0, "EX_");
   }
   W("done", "1");
   FileClose(g_file);
   Print("CHART_OBJECT_EXTENDED_PROBE_DONE");
}
