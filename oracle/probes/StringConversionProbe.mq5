// Original MetaEditor probe: implicit string/number conversion warning columns.
void OnStart()
{
   int empty_str = "";
   int single = "x";
   int escaped = "\n";
   int numeric_text = "42";
   double decimal_text = "1.5";
   string from_int = 7;
   Print(empty_str, single, escaped, numeric_text, decimal_text, from_int);
}
