// Original StringToColor probe: leading component handling and whitespace/hex prefixes.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
void S(const string name, const string text)
{
   W(name, ColorToString(StringToColor(text), false));
}
void OnStart()
{
   g_file = FileOpen("color_string_probe4.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   S("abc_1_2", "abc,1,2");
   S("clrnope_1_2", "clrNope,1,2");
   S("x_1_2", "x,1,2");
   S("dash_1_2", "- ,1,2");
   S("comma_abc_1_2", ",abc,1,2");
   S("comma_comma_abc_1_2", ",,abc,1,2");
   S("abc_only", "abc");
   S("comma_comma_abc", ",,abc");
   S("0_1_2", "0,1,2");
   S("comma_0_1_2", ",0,1,2");
   S("space0_1", " ,0,1");
   S("tab_comma_1_2", "\t,1,2");
   S("1_abc_2", "1,abc,2");
   S("1_0_2", "1,0,2");
   S("comma_only_digits", ",,1");
   S("comma_x5", ",x5,2");
   S("x5_1_2", "x5,1,2");
   S("hash_zz_1_2", "#zz,1,2");
   S("0x_1_2", "0x,1,2");
   S("0x_empty_1_2", "0x,,1,2");
   S("space_0x10_comma", " 0x10,1,2");
   S("lead_comma_0x10", ",0x10,1");
   S("comma_first_then_no_digit", ",abc");
   S("spaces_comma", "   ,1,2");
   S("semi_comma", ";,1,2");
   S("plus_comma", "+,1,2");
   S("minus_comma", "-,1,2");
   S("comma_plus5", ",+5,1");
   S("comma_neg5", ",-5,1");

   W("done", "1");
   FileClose(g_file);
   Print("COLOR_STRING_PROBE4_DONE");
}
