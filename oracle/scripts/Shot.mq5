// Original DegenView oracle helper: save the active chart as a fixed-size PNG.
#property script_show_inputs

input string FileName = "paired_mt5";
input int ImageWidth = 1200;
input int ImageHeight = 700;

void OnStart()
{
    ResetLastError();
    if(!ChartScreenShot(0, FileName + ".png", ImageWidth, ImageHeight, ALIGN_RIGHT))
        Print("ChartScreenShot failed: ", GetLastError());
    else
        Print("ChartScreenShot saved: ", FileName, ".png");
}
