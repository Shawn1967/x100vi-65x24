// The 383 replaced words: (address, new value). The words they replace are read from the
// firmware file at build time, so none of the original code is kept here. This is the default card.
pub const WORDS: &[(usize, u32)] = &[
    (0x014ae0cc, 0xa9bf7bfd), // 65:24 start, settings, sleep
    (0x014ae0d0, 0x9403c17c), // 65:24 start, settings, sleep
    (0x014ae0d4, 0xd0006c03), // 65:24 start, settings, sleep
    (0x014ae0d8, 0x910a7063), // 65:24 start, settings, sleep
    (0x014ae0dc, 0xd0006c85), // 65:24 start, settings, sleep
    (0x014ae0e0, 0x910a70a5), // 65:24 start, settings, sleep
    (0x014ae0e4, 0x52800024), // 65:24 start, settings, sleep
    (0x014ae0e8, 0x52800046), // 65:24 start, settings, sleep
    (0x014ae0ec, 0x39400061), // 65:24 start, settings, sleep
    (0x014ae0f0, 0x7100103f), // 65:24 start, settings, sleep
    (0x014ae0f4, 0x540000e1), // 65:24 start, settings, sleep
    (0x014ae0f8, 0x394000a2), // 65:24 start, settings, sleep
    (0x014ae0fc, 0x7100105f), // 65:24 start, settings, sleep
    (0x014ae100, 0x1a861042), // 65:24 start, settings, sleep
    (0x014ae104, 0x7100185f), // 65:24 start, settings, sleep
    (0x014ae108, 0x1a869042), // 65:24 start, settings, sleep
    (0x014ae10c, 0x39000062), // 65:24 start, settings, sleep
    (0x014ae110, 0x91100063), // 65:24 start, settings, sleep
    (0x014ae114, 0x911000a5), // 65:24 start, settings, sleep
    (0x014ae118, 0x71000484), // 65:24 start, settings, sleep
    (0x014ae11c, 0x54fffe81), // 65:24 start, settings, sleep
    (0x014ae120, 0xa8c17bfd), // 65:24 start, settings, sleep
    (0x014ae124, 0xd65f03c0), // 65:24 start, settings, sleep
    (0x014ae128, 0xa9bf7bfd), // 65:24 start, settings, sleep
    (0x014ae12c, 0x9403c165), // 65:24 start, settings, sleep
    (0x014ae130, 0xb0006d03), // 65:24 start, settings, sleep
    (0x014ae134, 0x91364463), // 65:24 start, settings, sleep
    (0x014ae138, 0xf0006d05), // 65:24 start, settings, sleep
    (0x014ae13c, 0x913644a5), // 65:24 start, settings, sleep
    (0x014ae140, 0x528000e4), // 65:24 start, settings, sleep
    (0x014ae144, 0x52800046), // 65:24 start, settings, sleep
    (0x014ae148, 0x39400061), // 65:24 start, settings, sleep
    (0x014ae14c, 0x7100103f), // 65:24 start, settings, sleep
    (0x014ae150, 0x540000e1), // 65:24 start, settings, sleep
    (0x014ae154, 0x394000a2), // 65:24 start, settings, sleep
    (0x014ae158, 0x7100105f), // 65:24 start, settings, sleep
    (0x014ae15c, 0x1a861042), // 65:24 start, settings, sleep
    (0x014ae160, 0x7100185f), // 65:24 start, settings, sleep
    (0x014ae164, 0x1a869042), // 65:24 start, settings, sleep
    (0x014ae168, 0x39000062), // 65:24 start, settings, sleep
    (0x014ae16c, 0x91100063), // 65:24 start, settings, sleep
    (0x014ae170, 0x911000a5), // 65:24 start, settings, sleep
    (0x014ae174, 0x71000484), // 65:24 start, settings, sleep
    (0x014ae178, 0x54fffe81), // 65:24 start, settings, sleep
    (0x014ae17c, 0xa8c17bfd), // 65:24 start, settings, sleep
    (0x014ae180, 0xd65f03c0), // 65:24 start, settings, sleep
    (0x014ae184, 0xa9bf7bfd), // 65:24 start, settings, sleep
    (0x014ae188, 0x9403c14e), // 65:24 start, settings, sleep
    (0x014ae18c, 0xb0008fa3), // 65:24 start, settings, sleep
    (0x014ae190, 0x91110063), // 65:24 start, settings, sleep
    (0x014ae194, 0x52800081), // 65:24 start, settings, sleep
    (0x014ae198, 0x39000061), // 65:24 start, settings, sleep
    (0x014ae19c, 0xa8c17bfd), // 65:24 start, settings, sleep
    (0x014ae1a0, 0xd65f03c0), // 65:24 start, settings, sleep
    (0x0156f58c, 0x97fcfad0), // 65:24 start, settings, sleep
    (0x015721c8, 0x97fcefef), // 65:24 start, settings, sleep
    (0x015725ac, 0x97fceedf), // 65:24 start, settings, sleep
    (0x0170c080, 0x00000001), // allow 65:24
    (0x0170c084, 0x00000001), // allow 65:24
    (0x0170c088, 0x00000001), // allow 65:24
    (0x0170c08c, 0x00000001), // allow 65:24
    (0x0170c090, 0x00000001), // allow 65:24
    (0x0170c094, 0x00000001), // allow 65:24
    (0x0170c098, 0x00000001), // allow 65:24
    (0x018d6538, 0x00dbe000), // menu rows
    (0x018d6540, 0x00dbe180), // menu labels
    (0x018f7af0, 0x00dbea80), // menu rows
    (0x018f7af8, 0x00dbebb0), // menu labels
    (0x0190ee28, 0x00dbf2d0), // menu rows
    (0x0190ee30, 0x00dbf450), // menu labels
    (0x019621e8, 0x00dbfd50), // menu rows
    (0x019621f0, 0x00dbfed0), // menu labels
    (0x01962220, 0x00dbfd50), // menu rows
    (0x01962228, 0x00dbfed0), // menu labels
    (0x019b36e0, 0x00000f30), // image size
    (0x019b36e4, 0x000005a0), // image size
    (0x019b3750, 0x00001e30), // image size
    (0x019b3754, 0x00000b28), // image size
    (0x019b37c0, 0x00001560), // image size
    (0x019b37c4, 0x000007e8), // image size
    (0x01b79abc, 0x0b281e30), // recording size
    (0x01b79ad0, 0x0b281e30), // recording size
    (0x01b79ae4, 0x0b281e30), // recording size
    (0x01b79c60, 0x07e81560), // recording size
    (0x01b79c74, 0x07e81560), // recording size
    (0x01b79c88, 0x07e81560), // recording size
    (0x01b79e04, 0x05a00f30), // recording size
    (0x01b79e18, 0x05a00f30), // recording size
    (0x01b79e2c, 0x05a00f30), // recording size
    (0x01b79fa8, 0x0b281e30), // recording size
    (0x01b79fbc, 0x0b281e30), // recording size
    (0x01b79fd0, 0x0b281e30), // recording size
    (0x01b7a14c, 0x07e81560), // recording size
    (0x01b7a160, 0x07e81560), // recording size
    (0x01b7a174, 0x07e81560), // recording size
    (0x01b7a2f0, 0x05a00f30), // recording size
    (0x01b7a304, 0x05a00f30), // recording size
    (0x01b7a318, 0x05a00f30), // recording size
    (0x01b7a8e4, 0x0000007a), // 640 layout
    (0x01b7a8e8, 0x00000280), // 640 layout
    (0x01b7a8ec, 0x000000ec), // 640 layout
    (0x01b7b050, 0x01845000), // file size limit
    (0x01b7b054, 0x0100a000), // file size limit
    (0x01b7b064, 0x01044000), // file size limit
    (0x01b7b068, 0x00b0a000), // file size limit
    (0x01b7b1f4, 0x00c51000), // file size limit
    (0x01b7b1f8, 0x00891000), // file size limit
    (0x01b7b208, 0x0084c000), // file size limit
    (0x01b7b20c, 0x0060e000), // file size limit
    (0x01b7b398, 0x00655000), // file size limit
    (0x01b7b39c, 0x004d4000), // file size limit
    (0x01b7b3ac, 0x0044f000), // file size limit
    (0x01b7b3b0, 0x00390000), // file size limit
    (0x01b7b618, 0x00000780), // playback preview size
    (0x01b7b61c, 0x000002c8), // playback preview size
    (0x01b7ec98, 0x00001e30), // develop width
    (0x01b7ecc4, 0x00001560), // develop width
    (0x01b7ecf0, 0x00000f30), // develop width
    (0x01b7f1f0, 0x00000b28), // develop height
    (0x01b7f21c, 0x000007e8), // develop height
    (0x01b7f248, 0x000005a0), // develop height
    (0x01ba2a54, 0x00000258), // framing 900
    (0x01ba2a5c, 0x00000000), // framing 900
    (0x01ba2a60, 0x00000086), // framing 900
    (0x01ba2a64, 0x00000086), // framing 900
    (0x01ba2a74, 0x0000014c), // framing 900
    (0x01ba2a7c, 0x00000086), // framing 900
    (0x01ba2c84, 0x00000354), // framing 1280
    (0x01ba2c8c, 0x00000036), // framing 1280
    (0x01ba2c90, 0x000000be), // framing 1280
    (0x01ba2c94, 0x000000be), // framing 1280
    (0x01ba2ca4, 0x000001d8), // framing 1280
    (0x01ba2cac, 0x000000f4), // framing 1280
    (0x02da8448, 0x528000a0), // 65:24 start, settings, sleep
    (0x02f9e400, 0x94bbe30d), // finder height
    (0x0306cc64, 0x7100101f), // RAW image area
    (0x0306cc68, 0x54ffff81), // RAW image area
    (0x0306cc6c, 0x52800300), // RAW image area
    (0x0306cc70, 0x72a00820), // RAW image area
    (0x0306cc74, 0xb9001680), // RAW image area
    (0x0306cc78, 0x528091e0), // RAW image area
    (0x0306cc7c, 0x79000a80), // RAW image area
    (0x0306cc80, 0x52816500), // RAW image area
    (0x0306cc84, 0x79001280), // RAW image area
    (0x0306cc88, 0x79001e80), // RAW image area
    (0x0306cc8c, 0x79002280), // RAW image area
    (0x0306cc90, 0x17ffffd5), // RAW image area
    (0x0306cc94, 0xd503201f), // RAW image area
    (0x0306cc98, 0xd503201f), // RAW image area
    (0x0306cc9c, 0xd503201f), // RAW image area
    (0x03600b54, 0x00000086), // live view box
    (0x03600b58, 0x00000384), // live view box
    (0x03600b5c, 0x0000014c), // live view box
    (0x03600c04, 0x000000f4), // live view box
    (0x03600c08, 0x00000500), // live view box
    (0x03600c0c, 0x000001d8), // live view box
    (0x03600cb0, 0x00000064), // live view box
    (0x03600cb4, 0x00000118), // live view box
    (0x03600cb8, 0x00000438), // live view box
    (0x03600cbc, 0x00000190), // live view box
    (0x03600da4, 0x02580384), // stream layout
    (0x03600da8, 0x00860000), // stream layout
    (0x03600dac, 0x014c0384), // stream layout
    (0x03600db0, 0x02580384), // stream layout
    (0x03600e80, 0x00360000), // stream layout
    (0x03600e84, 0x03540500), // stream layout
    (0x03600e88, 0x00f40000), // stream layout
    (0x03600e8c, 0x01d80500), // stream layout
    (0x03600e90, 0x03540500), // stream layout
    (0x03600f60, 0x00360000), // stream layout
    (0x03600f64, 0x03540500), // stream layout
    (0x03600f68, 0x00f40000), // stream layout
    (0x03600f6c, 0x01d80500), // stream layout
    (0x03600f70, 0x03540500), // stream layout
    (0x04062724, 0x00000086), // live view box 2
    (0x0406272c, 0x00000086), // live view box 2
    (0x04062730, 0x00000384), // live view box 2
    (0x04062734, 0x0000014c), // live view box 2
    (0x04062874, 0x000000f4), // live view box 2
    (0x0406287c, 0x000000f4), // live view box 2
    (0x04062880, 0x00000500), // live view box 2
    (0x04062884, 0x000001d8), // live view box 2
    (0x05ace0bc, 0x54001661), // wide lines
    (0x05ace1e8, 0x940f081a), // wide marks
    (0x05ace1ec, 0x2a0003f3), // wide marks
    (0x05ace1f0, 0x940f0822), // wide marks
    (0x05ace1f4, 0x940f236e), // wide marks
    (0x05ace1f8, 0xb9412ff6), // wide marks
    (0x05ace1fc, 0x1a9f02d6), // wide marks
    (0x05ace200, 0x0ab67ed6), // wide marks
    (0x05ace204, 0xb9413fe1), // wide marks
    (0x05ace208, 0x7a400020), // wide marks
    (0x05ace20c, 0x1a80b037), // wide marks
    (0x05ace210, 0x5281c9d4), // wide marks
    (0x05ace214, 0xf2bfe014), // wide marks
    (0x05ace218, 0x91000a82), // wide marks
    (0x05ace21c, 0x2a1603e1), // wide marks
    (0x05ace220, 0x52800000), // wide marks
    (0x05ace228, 0x91000e80), // wide marks
    (0x05ace22c, 0x97fec2b8), // wide marks
    (0x05ace230, 0x13001c00), // wide marks
    (0x05ace234, 0x4b000260), // wide marks
    (0x05ace238, 0x91000e82), // wide marks
    (0x05ace23c, 0x2a1603e1), // wide marks
    (0x05ace240, 0x97fec81e), // wide marks
    (0x05ace244, 0xaa1403e0), // wide marks
    (0x05ace248, 0x97fec2b6), // wide marks
    (0x05ace24c, 0x13001c00), // wide marks
    (0x05ace250, 0x4b0002e1), // wide marks
    (0x05ace254, 0xaa1403e2), // wide marks
    (0x05ace258, 0x52800020), // wide marks
    (0x05ace25c, 0x97fec817), // wide marks
    (0x05ace260, 0x91000695), // wide marks
    (0x05ace264, 0xaa1503e0), // wide marks
    (0x05ace268, 0x97fec2a9), // wide marks
    (0x05ace26c, 0x13001c00), // wide marks
    (0x05ace270, 0x4b000278), // wide marks
    (0x05ace274, 0xaa1503e0), // wide marks
    (0x05ace278, 0x97fec2aa), // wide marks
    (0x05ace27c, 0x13001c00), // wide marks
    (0x05ace280, 0x4b0002e1), // wide marks
    (0x05ace284, 0x2a1803e0), // wide marks
    (0x05ace288, 0xaa1503e2), // wide marks
    (0x05ace28c, 0x97fec80b), // wide marks
    (0x05ace290, 0xd503201f), // wide marks
    (0x05ace294, 0x35000536), // wide lines
    (0x05ace310, 0x54fffd80), // wide lines
    (0x05ace334, 0x17ffffe3), // wide lines
    (0x05ace338, 0x90002058), // wide lines
    (0x05ace33c, 0x91006318), // wide lines
    (0x05ace340, 0x52800228), // wide lines
    (0x05ace344, 0x390003e8), // wide lines
    (0x05ace348, 0x52800020), // wide lines
    (0x05ace34c, 0x52800381), // wide lines
    (0x05ace350, 0x11000ec2), // wide lines
    (0x05ace354, 0x51007263), // wide lines
    (0x05ace358, 0x11000844), // wide lines
    (0x05ace35c, 0x52800045), // wide lines
    (0x05ace360, 0xaa1803e6), // wide lines
    (0x05ace364, 0x12800007), // wide lines
    (0x05ace368, 0x97fec0fd), // wide lines
    (0x05ace36c, 0x52800020), // wide lines
    (0x05ace370, 0x52800381), // wide lines
    (0x05ace374, 0x510016e2), // wide lines
    (0x05ace378, 0x51007263), // wide lines
    (0x05ace37c, 0x11000844), // wide lines
    (0x05ace380, 0x1400000c), // wide lines
    (0x05ace3b0, 0x52800045), // wide lines
    (0x05ace3b4, 0xaa1803e6), // wide lines
    (0x05ace3b8, 0x12800007), // wide lines
    (0x05ace3bc, 0x97fec0e8), // wide lines
    (0x05ace3c0, 0x17ffffb6), // wide lines
    (0x05ace3c4, 0xd503201f), // wide lines
    (0x05ace3c8, 0xd503201f), // wide lines
    (0x05ace3cc, 0xd503201f), // wide lines
    (0x05ace3d0, 0xd503201f), // wide lines
    (0x05ace3d4, 0xd503201f), // wide lines
    (0x05ad9120, 0x54000161), // size line
    (0x05ad9134, 0x14000049), // size line
    (0x05ad9138, 0x7100101f), // size line
    (0x05ad913c, 0x540008e1), // size line
    (0x05ad9140, 0x52816515), // size line
    (0x05ad9144, 0x5283c613), // size line
    (0x05ad9148, 0x14000015), // size line
    (0x05ad914c, 0x7100101f), // size line
    (0x05ad9154, 0x5280fd15), // size line
    (0x05ad9158, 0x5282ac13), // size line
    (0x05ad9178, 0x54fffe01), // size line
    (0x05ad9298, 0x54000141), // size line
    (0x05ad92c0, 0x7100101f), // size line
    (0x05ad92c4, 0x54fffca1), // size line
    (0x05ad92c8, 0x5280b415), // size line
    (0x05ad92cc, 0x5281e613), // size line
    (0x05ad92d0, 0x17ffffb3), // size line
    (0x05e96f70, 0x52800002), // icon lookup
    (0x05e96f74, 0x14000001), // icon lookup
    (0x05e96f78, 0x929fffe1), // icon lookup
    (0x05e96f7c, 0xf2a02001), // icon lookup
    (0x05e96f80, 0x8b010001), // icon lookup
    (0x05e96f84, 0xd2822920), // icon lookup
    (0x05e96f88, 0xeb00003f), // icon lookup
    (0x05e96f8c, 0x540000c8), // icon lookup
    (0x05e96f90, 0x54000440), // icon lookup
    (0x05e96f94, 0xd133c020), // icon lookup
    (0x05e96f98, 0xf100181f), // icon lookup
    (0x05e96f9c, 0x54000443), // icon lookup
    (0x05e96fa0, 0x1400000a), // icon lookup
    (0x05e96fa4, 0xd2800000), // icon lookup
    (0x05e96fa8, 0xd65f03c0), // icon lookup
    (0x05e96fac, 0xb0ff2963), // wide marks
    (0x05e96fb0, 0xf9443863), // wide marks
    (0x05e96fb4, 0xb9411c63), // wide marks
    (0x05e96fb8, 0x7100107f), // wide marks
    (0x05e96fc0, 0x52800022), // icon lookup
    (0x05e96fc4, 0x17ffffed), // icon lookup
    (0x05e96fc8, 0xd13a3820), // icon lookup
    (0x05e96fcc, 0xf1000c1f), // icon lookup
    (0x05e96fd0, 0x54000103), // icon lookup
    (0x05e96fd4, 0xd131b020), // icon lookup
    (0x05e96fd8, 0xf1000c1f), // icon lookup
    (0x05e96fdc, 0x540000e3), // icon lookup
    (0x05e96fe0, 0xd0fd3fa0), // icon lookup
    (0x05e96fe4, 0x913ec000), // icon lookup
    (0x05e96fe8, 0x8b011001), // icon lookup
    (0x05e96fec, 0x1400001f), // icon lookup
    (0x05e96ff0, 0x91001800), // icon lookup
    (0x05e96ff4, 0x1400000c), // icon lookup
    (0x05e96ff8, 0x91002400), // icon lookup
    (0x05e96ffc, 0x1400000a), // icon lookup
    (0x05e97000, 0xd503201f), // icon lookup
    (0x05e97004, 0xd503201f), // icon lookup
    (0x05e97008, 0xd503201f), // icon lookup
    (0x05e9700c, 0xd503201f), // icon lookup
    (0x05e97010, 0x52800042), // icon lookup
    (0x05e97014, 0x17ffffd9), // icon lookup
    (0x05e97018, 0xd0fd7341), // icon lookup
    (0x05e9701c, 0x912f6021), // icon lookup
    (0x05e97020, 0x14000012), // icon lookup
    (0x05e97024, 0xb0fd7981), // icon lookup
    (0x05e97028, 0x91000021), // icon lookup
    (0x05e9702c, 0x8b001021), // icon lookup
    (0x05e97030, 0x1400000e), // icon lookup
    (0x05e97034, 0x1e20404e), // finder height
    (0x05e97038, 0x90ff2960), // finder height
    (0x05e9703c, 0xf9443800), // finder height
    (0x05e97040, 0xb9411c00), // finder height
    (0x05e97044, 0x7100101f), // finder height
    (0x05e97048, 0x54000081), // finder height
    (0x05e9704c, 0x52a7e1c0), // finder height
    (0x05e97050, 0x1e270000), // finder height
    (0x05e97054, 0x1e2009ce), // finder height
    (0x05e97058, 0xd65f03c0), // finder height
    (0x05e9705c, 0xd503201f), // icon lookup
    (0x05e97060, 0x52800062), // icon lookup
    (0x05e97064, 0x17ffffc5), // icon lookup
    (0x05e97068, 0x370800c2), // icon lookup
    (0x05e9706c, 0x37000062), // icon lookup
    (0x05e97070, 0x79400020), // icon lookup
    (0x05e97074, 0xd65f03c0), // icon lookup
    (0x05e97078, 0x79400420), // icon lookup
    (0x05e9707c, 0xd65f03c0), // icon lookup
    (0x05e97080, 0x37000062), // icon lookup
    (0x05e97084, 0xb9400420), // icon lookup
    (0x05e97088, 0xd65f03c0), // icon lookup
    (0x05e9708c, 0xf9400420), // icon lookup
    (0x05e97090, 0xd65f03c0), // icon lookup
    (0x05e97094, 0xd503201f), // icon lookup
    (0x05e97098, 0xd503201f), // icon lookup
    (0x05e9709c, 0xd503201f), // icon lookup
    (0x05e970a0, 0xd503201f), // icon lookup
    (0x05e970a4, 0xd503201f), // icon lookup
    (0x05e970a8, 0xd503201f), // icon lookup
    (0x05e970ac, 0xd503201f), // icon lookup
    (0x0635d890, 0x0b281e30), // encoder size
    (0x0635d894, 0x00000001), // encoder size
    (0x0635d898, 0x00000016), // encoder size
    (0x0635d89c, 0x07e81560), // encoder size
    (0x0635d8a0, 0x00000001), // encoder size
    (0x0635d8a4, 0x00000017), // encoder size
    (0x0635d8a8, 0x05a00f30), // encoder size
    (0x0635d8b0, 0x00000018), // encoder size
    (0x0635d8b4, 0x00000000), // encoder size stop
    (0x0635d8b8, 0x00000004), // encoder size stop
    (0x0635d8bc, 0x00000036), // encoder size stop
    (0x0635de0c, 0x00000018), // encoder quality value
    (0x0635de1c, 0x00000019), // encoder quality value
    (0x0635de2c, 0x0000001a), // encoder quality value
    (0x0635de3c, 0x0000001b), // encoder quality value
    (0x0635de4c, 0x0000001c), // encoder quality value
    (0x0635de5c, 0x0000001d), // encoder quality value
    (0x0635df4c, 0x0000001e), // encoder quality value
    (0x0635df5c, 0x0000001f), // encoder quality value
    (0x0635df6c, 0x00000020), // encoder quality value
    (0x0635df7c, 0x00000021), // encoder quality value
    (0x0635df8c, 0x00000022), // encoder quality value
    (0x0635df9c, 0x00000023), // encoder quality value
    (0x063bb400, 0x540000a0), // RAW conversion ratio
    (0x063bb404, 0x71001c1f), // RAW conversion ratio
    (0x063bb408, 0x540002c1), // RAW conversion ratio
    (0x063bb40c, 0x52800080), // RAW conversion ratio
    (0x063bb410, 0xd503201f), // RAW conversion ratio
    (0x063bb414, 0xb0ffb4e1), // RAW conversion ratio
    (0x063bb418, 0xb90fd420), // RAW conversion ratio
];

/// The one word that stops AUTO POWER OFF. Leaving it out keeps the camera's own setting.
pub const STAY_AWAKE: usize = 0x02da8448;

/// Words that replace or join the ones above when a PERFORMANCE mode is chosen. They set the mode
/// after the saved settings load, and keep it out of the settings that are saved.
pub const PERFORMANCE: &[(usize, u32)] = &[
    (0x014ae0e4, 0x385b90a1),
    (0x014ae0e8, 0x381b9061),
    (0x014ae0ec, 0x52800024),
    (0x014ae0f0, 0x52800046),
    (0x014ae0f4, 0x39400061),
    (0x014ae0f8, 0x7100103f),
    (0x014ae0fc, 0x540000e1),
    (0x014ae100, 0x394000a2),
    (0x014ae104, 0x7100105f),
    (0x014ae108, 0x1a861042),
    (0x014ae10c, 0x7100185f),
    (0x014ae110, 0x1a869042),
    (0x014ae114, 0x39000062),
    (0x014ae118, 0x91100063),
    (0x014ae11c, 0x911000a5),
    (0x014ae120, 0x71000484),
    (0x014ae124, 0x54fffe81),
    (0x014ae128, 0xa8c17bfd),
    (0x014ae12c, 0xd65f03c0),
    (0x014ae130, 0xa9bf7bfd),
    (0x014ae134, 0x9403c163),
    (0x014ae138, 0xb0006d03),
    (0x014ae13c, 0x91364463),
    (0x014ae140, 0xf0006d05),
    (0x014ae144, 0x913644a5),
    (0x014ae148, 0x528000e4),
    (0x014ae14c, 0x52800046),
    (0x014ae150, 0x39400061),
    (0x014ae154, 0x7100103f),
    (0x014ae158, 0x540000e1),
    (0x014ae15c, 0x394000a2),
    (0x014ae160, 0x7100105f),
    (0x014ae164, 0x1a861042),
    (0x014ae168, 0x7100185f),
    (0x014ae16c, 0x1a869042),
    (0x014ae170, 0x39000062),
    (0x014ae174, 0x91100063),
    (0x014ae178, 0x911000a5),
    (0x014ae17c, 0x71000484),
    (0x014ae180, 0x54fffe81),
    (0x014ae184, 0xa8c17bfd),
    (0x014ae188, 0xd65f03c0),
    (0x014ae18c, 0xa9bf7bfd),
    (0x014ae190, 0x9403c14c),
    (0x014ae194, 0xb0008fa3),
    (0x014ae198, 0x91110063),
    (0x014ae19c, 0x52800081),
    (0x014ae1a0, 0x39000061),
    (0x014ae1a4, 0x52800001),
    (0x014ae1a8, 0x381b9061),
    (0x014ae1ac, 0xa8c17bfd),
    (0x014ae1b0, 0xd65f03c0),
    (0x015721c8, 0x97fceff1),
    (0x015725ac, 0x97fceee1),
];

/// The word above that holds the mode: 0 NORMAL, 1 ECONOMY, 2 BOOST, in bits 5 and up.
pub const PERFORMANCE_MODE: usize = 0x014ae1a4;
