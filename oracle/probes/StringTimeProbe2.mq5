// Original MT5 oracle probe 2: remaining StringToTime parser quirks.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("string_time_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   datetime local = TimeLocal();
   FileWriteString(g_file, "local=" + IntegerToString((long)local) + " local.str=" + TimeToString(local, 7) + "\r\n");
   string cases[] = {
      "2026.12.23 1.2.3",
      "2026.12.23 05.06.07",
      "2026.12.23 11.30.59",
      "2026.12.23 23.59.59",
      "2026.12.23 24.00.00",
      "2026.12.23 01.02",
      "2026.12.23 1.2",
      "2026.12.23 59",
      "2026 12",
      "2026 12 23",
      "2026 12 23 11",
      "2026 12 23 11:30",
      "2026 12 23 11 30 59",
      "12 23 2026",
      "2026 1 2",
      "2026 13 40",
      "2026 12 23 extra",
      "202612231",
      "2026122311",
      "20261223113",
      "202612231130",
      "2026122311305",
      "20261223113059",
      "202612231130590",
      "2026122311305900",
      "20261223113059000",
      "00000000",
      "000000000",
      "0000000000",
      "00000101",
      "00000101000000",
      "0000.01.01",
      "0000.00.00",
      "0001.01.01",
      "0002.01.01",
      "0010.01.01",
      "0031.01.01",
      "0050.01.01",
      "0069.01.01",
      "0070.01.01",
      "0100.01.01",
      "0150.01.01",
      "0199.01.01",
      "0200.01.01",
      "1000.01.01",
      "1500.01.01",
      "1599.01.01",
      "1600.01.01",
      "1601.01.01",
      "1602.01.01",
      "1700.01.01",
      "1800.01.01",
      "1900.01.01",
      "1969.01.01",
      "1969.12.31",
      "1601.12.31",
      "1601.06.15",
      "0000.06.15",
      "0001.06.15",
      "1234567",
      "1000000",
      "9999999",
      "0000001",
      "12345678",
      "01234567",
      "0000000",
      "0",
      "00",
      "000",
      "0000",
      "00000",
      "000000",
      "01",
      "10",
      "11",
      "0011",
      "0011:30",
      "0000:00",
      "0:00"
   };
   for(int i = 0; i < ArraySize(cases); i++)
   {
      datetime value = StringToTime(cases[i]);
      W("in." + IntegerToString(i), cases[i]);
      W("out." + IntegerToString(i), IntegerToString((long)value));
   }
   FileClose(g_file);
   Print("STRING_TIME_PROBE2_DONE");
}
