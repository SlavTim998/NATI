package online.mnati.archive;
final class Core {
    static {System.loadLibrary("nati_mobile");}
    static native String run(String folder,int operation) throws java.io.IOException;
}
