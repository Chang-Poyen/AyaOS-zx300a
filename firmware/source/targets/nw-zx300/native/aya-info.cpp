// Host-only renderer. Reuses the same vector glyphs and coverage algorithm as the ARM helper.
// Usage: aya-info ayaos_wordmark.png [generated-logo-file preview.png]
#define PM_HOST 1
#define main pmsplash_main
#include "pmsplash.cpp"
#undef main
#include <png.h>
#include <vector>
static bool saveImage(const char *path, unsigned width, unsigned height, unsigned format, const unsigned char *data) {
    png_image im{};
    im.version = PNG_IMAGE_VERSION;
    im.width = width; im.height = height; im.format = format;
    return png_image_write_to_file(&im, path, 0, data, 0, nullptr) != 0;
}
int main(int argc, char **argv) {
    if (argc != 2 && argc != 4) return 1;
    constexpr int w=184,h=54;
    const double scale = 1.125;
    std::vector<unsigned char> mask(kW*kH,0), pixels(w*h*2,255);
    Shapes letters{};
    word(letters, 3.5, 3.25, scale);
    draw(mask.data(),letters,kWK*scale);
    for (int y=0; y<h; ++y) for(int x=0; x<w; ++x) pixels[2*(w*y+x)+1]=mask[y*kW+x];
    if (!saveImage(argv[1],w,h,PNG_FORMAT_GA,pixels.data())) return 2;
    if (argc == 4) {
        FILE *fp=fopen(argv[2],"rb");
        if (!fp) return 3;
        std::vector<unsigned char> data(kPart), image(kImage), rgb(kW*kH*3);
        if (fread(data.data(),1,kPart,fp)!=kPart) return 4;
        fclose(fp);
        auto body=data.data()+512;
        unsigned a=le32(body+8), b=le32(body+12);
        if (a>=b || b>kPart-512 || !inflateZ(image.data(), kImage, body+a,b-a)) return 5;
        for (unsigned i=0;i<kW*kH;++i) {
            unsigned c=image[i*2]|(image[i*2+1]<<8);
            rgb[i*3]=((c>>11)*255+15)/31;
            rgb[i*3+1]=(((c>>5)&63)*255+31)/63;
            rgb[i*3+2]=((c&31)*255+15)/31;
        }
        if (!saveImage(argv[3],kW,kH,PNG_FORMAT_RGB,rgb.data())) return 6;
    }
    return 0;
}
