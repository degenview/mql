// Original MT5 oracle probe: object name truncation and ObjectName ordering.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("object_name_order_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   long cid = ChartID();
   string x63 = "";
   for(int i = 0; i < 63; i++) x63 += "x";
   string x64 = x63 + "y";
   string x512 = x64;
   while(StringLen(x512) < 512) x512 += "z";

   ResetLastError();
   bool c64 = ObjectCreate(cid, x64, OBJ_HLINE, 0, 0, 1.0);
   int e64 = GetLastError();
   ResetLastError();
   string stored = ObjectGetString(cid, x64, OBJPROP_NAME);
   int es = GetLastError();
   W("long64.create", string(c64 ? 1 : 0) + "," + IntegerToString(e64));
   W("long64.name", IntegerToString(StringLen(stored)) + "," + IntegerToString(es) + "," + stored);
   ResetLastError();
   int f64 = ObjectFind(cid, x64);
   W("long64.find64", IntegerToString(f64) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int f63 = ObjectFind(cid, x63);
   W("long64.find63", IntegerToString(f63) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   bool d63 = ObjectDelete(cid, x63);
   W("long64.del63", string(d63 ? 1 : 0) + "," + IntegerToString(GetLastError()) + "," + IntegerToString(ObjectsTotal(cid)));

   string a64 = x63 + "A";
   string b64 = x63 + "B";
   ResetLastError();
   bool ca = ObjectCreate(cid, a64, OBJ_HLINE, 0, 0, 1.0);
   int ea = GetLastError();
   ResetLastError();
   bool cb = ObjectCreate(cid, b64, OBJ_HLINE, 0, 0, 2.0);
   int eb = GetLastError();
   W("same63.create", string(ca ? 1 : 0) + "," + IntegerToString(ea) + "," + string(cb ? 1 : 0) + "," + IntegerToString(eb) + "," + IntegerToString(ObjectsTotal(cid)));
   ResetLastError();
   string na = ObjectName(cid, 0);
   W("same63.name0", IntegerToString(StringLen(na)) + "," + na + "," + IntegerToString(GetLastError()));
   ObjectsDeleteAll(cid, x63);

   ResetLastError();
   bool cr512 = ObjectCreate(cid, x512, OBJ_HLINE, 0, 0, 1.0);
   int e512 = GetLastError();
   ResetLastError();
   string s512 = ObjectGetString(cid, x512, OBJPROP_NAME);
   W("long512.create", string(cr512 ? 1 : 0) + "," + IntegerToString(e512) + "," + IntegerToString(StringLen(s512)));
   ObjectsDeleteAll(cid, x63);

   string names[3] = {"Zeta", "Alpha", "Middle"};
   for(int i = 0; i < 3; i++)
      ObjectCreate(cid, names[i], OBJ_HLINE, 0, 0, 1.0 + i);
   for(int i = 0; i < 3; i++)
   {
      ResetLastError();
      string nm = ObjectName(cid, i);
      W("order." + IntegerToString(i), nm + "," + IntegerToString(GetLastError()));
   }
   ObjectsDeleteAll(cid, "Zeta");
   ObjectsDeleteAll(cid, "Alpha");
   ObjectsDeleteAll(cid, "Middle");

   W("done", "1");
   FileClose(g_file);
   Print("OBJECT_NAME_ORDER_PROBE_DONE");
}
