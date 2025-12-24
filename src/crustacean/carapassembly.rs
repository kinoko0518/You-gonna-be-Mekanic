type VMBit = u16;

enum Carapassembly {
    ///////// マシン制御 /////////
    // 腕レベル命令
    // 腕選択命令(0ベース，上から)
    // 入力はポインタとして解釈される
    SEL(VMBit),
    // 関節ロック
    // 入力はポインタとして解釈される
    LCK(VMBit),
    // 点火
    // 入力はポインタとして解釈される
    IGN(VMBit),
    // 火力設定
    // 入力はポインタとして解釈される
    REV(VMBit),
    // 関節レベル命令
    // 関節選択(0ベース，付け根から)
    // 入力はポインタとして解釈される
    SLJ(VMBit),
    // 理想角度決定
    // 入力はポインタとして解釈される
    ANG(VMBit),
    // 回転トルク決定
    // 入力はポインタとして解釈される
    TRQ(VMBit),
    // 関節の先端からレイを発射し，
    // 衝突したのが敵なら1，壁なら0をCXに格納
    CHK,
    ///////// センサ /////////
    // 最も近い敵の角度を汎用レジスタCXに格納
    ENR,
    // 最も近い敵の位置を汎用レジスタCXに格納
    END,
    // X軸沿いにレイを飛ばしたときの距離を汎用レジスタCXに格納
    // 0なら左方向，1なら右方向
    // 何にも衝突しなければ0xFF
    XDT(bool),
    // Y軸沿いにレイを飛ばしたときの距離を汎用レジスタCXに格納
    // 0なら下方向，1なら上方向
    // 何にも衝突しなければ0xFF
    YDT(bool),
    ///////// 制御フロー /////////
    // ポインタ2つを受け取り，比較結果をBXに格納
    // 1なら左オペランドは右オペランドより小さい
    // 0なら左オペランドと右オペランドは等しい
    // 2なら左オペランドは右オペランドより大きい
    CMP(VMBit, VMBit),
    // ヘッドをオペランドのアドレスに移動
    JMP(VMBit),
    // BXが0ならヘッドをオペランドのアドレスに移動
    JE(VMBit),
    // BXが0でなければヘッドをオペランドのアドレスに移動
    JNE(VMBit),
    // BXが1ならヘッドをオペランドのアドレスに移動
    JL(VMBit),
    // BXが2でなければヘッドをオペランドのアドレスに移動
    JLE(VMBit),
    // BXが2ならヘッドをオペランドのアドレスに移動
    JG(VMBit),
    // BXが1でなければヘッドをオペランドのアドレスに移動
    JGE(VMBit),
    // スタックに次のアドレスをpushしてオペランドのアドレスに移動
    CALL(VMBit),
    // スタックから1つpopしたアドレスに移動
    RET,
    ///////// 数値操作 /////////
    // 左オペランドのポインタに右オペランドの
    // ポインタの指し示す値を移動
    MOV(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドの即値を移動
    ASN(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値を加算したものをAXに保存
    ADD(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値を減算したものをAXに保存
    SUB(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値を乗算したものをAXに保存
    MUL(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値を除算したものをAXに保存
    DIV(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値を剰余算したものをAXに保存
    SUR(VMBit, VMBit),
    // 左オペランドのポインタの示す値をビット反転したものをAXに保存
    NEG(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値をビット加算したものをAXに保存
    OR(VMBit, VMBit),
    // 左オペランドのポインタに右オペランドのポイントの示す値をビット乗算したものをAXに保存
    AND(VMBit, VMBit),
}

struct JointRegisterSet {
    ideal_rot: u16,
    torque: u16,
}

struct HandRegisterSet {
    ignite: bool,
    rev: u16,
    overheat_duration: u16,
    joints: [JointRegisterSet; 2],
}

pub struct CrustaceanVM {
    left_hand: HandRegisterSet,
    right_hand: HandRegisterSet,
    tape: Vec<Carapassembly>,
    call_stack: [VMBit; 256],
    call_stack_pointer: usize,
    // 0x00は常に0
    // 0x01 - 0x06まではAX，BX，CX，DX，EXとして特別に確保
    // これらの領域はニューモニックが書き換えるので読み取り専用推奨
    // AXは計算ニューモニック専用
    // BXは比較ニューモニック専用
    // CXはセンサニューモニック専用
    main_memory: [VMBit; 1024],
    hand_selected: u8,
    joint_selected: u8,
}
