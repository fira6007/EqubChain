/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/equbchain.json`.
 */
export type Equbchain = {
  "address": "F5hhkkWtKaoCe2DbPaRsqFEmHiHRNbcqVs7nYt77gE3u",
  "metadata": {
    "name": "equbchain",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Created with Anchor"
  },
  "instructions": [
    {
      "name": "activateCircle",
      "discriminator": [
        198,
        188,
        54,
        136,
        74,
        122,
        33,
        63
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          }
        },
        {
          "name": "round",
          "writable": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "cancelCircle",
      "discriminator": [
        235,
        90,
        15,
        94,
        27,
        245,
        101,
        23
      ],
      "accounts": [
        {
          "name": "organizer",
          "signer": true,
          "relations": [
            "circle"
          ]
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          }
        }
      ],
      "args": []
    },
    {
      "name": "claimBond",
      "discriminator": [
        173,
        34,
        157,
        61,
        45,
        120,
        246,
        11
      ],
      "accounts": [
        {
          "name": "wallet",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "member"
          ]
        },
        {
          "name": "member",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              },
              {
                "kind": "account",
                "path": "wallet"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "contribute",
      "discriminator": [
        82,
        33,
        68,
        131,
        32,
        0,
        205,
        95
      ],
      "accounts": [
        {
          "name": "wallet",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "round",
            "member"
          ]
        },
        {
          "name": "round",
          "writable": true
        },
        {
          "name": "member",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              },
              {
                "kind": "account",
                "path": "wallet"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "coverMissed",
      "discriminator": [
        111,
        83,
        152,
        171,
        39,
        155,
        31,
        70
      ],
      "accounts": [
        {
          "name": "caller",
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "round",
            "member"
          ]
        },
        {
          "name": "round",
          "writable": true
        },
        {
          "name": "member",
          "writable": true
        }
      ],
      "args": []
    },
    {
      "name": "createCircle",
      "discriminator": [
        186,
        99,
        49,
        131,
        31,
        51,
        13,
        198
      ],
      "accounts": [
        {
          "name": "organizer",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "organizer"
              },
              {
                "kind": "arg",
                "path": "circleId"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "circleId",
          "type": "u64"
        },
        {
          "name": "maxMembers",
          "type": "u8"
        },
        {
          "name": "contribution",
          "type": "u64"
        },
        {
          "name": "bond",
          "type": "u64"
        },
        {
          "name": "periodSecs",
          "type": "u32"
        },
        {
          "name": "graceSecs",
          "type": "u32"
        },
        {
          "name": "drawMode",
          "type": {
            "defined": {
              "name": "drawMode"
            }
          }
        },
        {
          "name": "joinMode",
          "type": {
            "defined": {
              "name": "joinMode"
            }
          }
        },
        {
          "name": "metadataHash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ]
    },
    {
      "name": "createInvite",
      "discriminator": [
        160,
        94,
        130,
        54,
        134,
        245,
        255,
        229
      ],
      "accounts": [
        {
          "name": "organizer",
          "writable": true,
          "signer": true,
          "relations": [
            "circle"
          ]
        },
        {
          "name": "circle",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          }
        },
        {
          "name": "invite",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  105,
                  110,
                  118,
                  105,
                  116,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              },
              {
                "kind": "arg",
                "path": "invitee"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "invitee",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "joinCircle",
      "discriminator": [
        231,
        168,
        235,
        18,
        99,
        12,
        22,
        7
      ],
      "accounts": [
        {
          "name": "wallet",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          }
        },
        {
          "name": "member",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              },
              {
                "kind": "account",
                "path": "wallet"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "invite",
          "writable": true,
          "optional": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "leaveCircle",
      "discriminator": [
        90,
        250,
        45,
        116,
        132,
        126,
        209,
        126
      ],
      "accounts": [
        {
          "name": "wallet",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "member"
          ]
        },
        {
          "name": "member",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              },
              {
                "kind": "account",
                "path": "wallet"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "openNextRound",
      "discriminator": [
        234,
        120,
        202,
        62,
        95,
        202,
        67,
        197
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "prevRound"
          ]
        },
        {
          "name": "prevRound"
        },
        {
          "name": "nextRound",
          "writable": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "payout",
      "discriminator": [
        149,
        140,
        194,
        236,
        174,
        189,
        6,
        239
      ],
      "accounts": [
        {
          "name": "caller",
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "round",
            "winnerMember"
          ]
        },
        {
          "name": "round",
          "writable": true
        },
        {
          "name": "winnerMember",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "circle"
              }
            ]
          }
        },
        {
          "name": "destination",
          "writable": true
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "requestDraw",
      "discriminator": [
        22,
        180,
        8,
        81,
        47,
        21,
        86,
        159
      ],
      "accounts": [
        {
          "name": "caller",
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "round"
          ]
        },
        {
          "name": "round",
          "writable": true
        }
      ],
      "args": []
    },
    {
      "name": "settleDraw",
      "discriminator": [
        175,
        154,
        75,
        30,
        118,
        117,
        107,
        194
      ],
      "accounts": [
        {
          "name": "caller",
          "signer": true
        },
        {
          "name": "circle",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  105,
                  114,
                  99,
                  108,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "circle.organizer",
                "account": "circle"
              },
              {
                "kind": "account",
                "path": "circle.circleId",
                "account": "circle"
              }
            ]
          },
          "relations": [
            "round"
          ]
        },
        {
          "name": "round",
          "writable": true
        },
        {
          "name": "slotHashes",
          "address": "SysvarS1otHashes111111111111111111111111111"
        }
      ],
      "args": []
    }
  ],
  "accounts": [
    {
      "name": "circle",
      "discriminator": [
        27,
        59,
        8,
        117,
        62,
        199,
        222,
        252
      ]
    },
    {
      "name": "invite",
      "discriminator": [
        230,
        17,
        253,
        74,
        50,
        78,
        85,
        101
      ]
    },
    {
      "name": "member",
      "discriminator": [
        54,
        19,
        162,
        21,
        29,
        166,
        17,
        198
      ]
    },
    {
      "name": "round",
      "discriminator": [
        87,
        127,
        165,
        51,
        73,
        78,
        116,
        174
      ]
    }
  ],
  "events": [
    {
      "name": "bondClaimed",
      "discriminator": [
        4,
        151,
        48,
        253,
        112,
        78,
        238,
        101
      ]
    },
    {
      "name": "circleActivated",
      "discriminator": [
        51,
        154,
        7,
        151,
        152,
        15,
        187,
        79
      ]
    },
    {
      "name": "circleCancelled",
      "discriminator": [
        157,
        78,
        233,
        166,
        164,
        172,
        132,
        75
      ]
    },
    {
      "name": "circleCompleted",
      "discriminator": [
        188,
        139,
        54,
        215,
        94,
        34,
        139,
        54
      ]
    },
    {
      "name": "circleCreated",
      "discriminator": [
        210,
        110,
        215,
        179,
        247,
        145,
        243,
        135
      ]
    },
    {
      "name": "contributionMade",
      "discriminator": [
        81,
        218,
        72,
        109,
        93,
        96,
        131,
        199
      ]
    },
    {
      "name": "drawRequested",
      "discriminator": [
        59,
        172,
        219,
        42,
        28,
        94,
        93,
        75
      ]
    },
    {
      "name": "drawSettled",
      "discriminator": [
        137,
        166,
        132,
        30,
        8,
        142,
        219,
        129
      ]
    },
    {
      "name": "inviteCreated",
      "discriminator": [
        235,
        199,
        139,
        187,
        39,
        87,
        241,
        124
      ]
    },
    {
      "name": "memberDefaulted",
      "discriminator": [
        35,
        214,
        165,
        144,
        170,
        135,
        39,
        136
      ]
    },
    {
      "name": "memberJoined",
      "discriminator": [
        156,
        199,
        149,
        88,
        193,
        203,
        191,
        210
      ]
    },
    {
      "name": "memberLeft",
      "discriminator": [
        48,
        83,
        72,
        92,
        111,
        227,
        133,
        142
      ]
    },
    {
      "name": "missedCovered",
      "discriminator": [
        142,
        54,
        163,
        136,
        72,
        13,
        200,
        250
      ]
    },
    {
      "name": "payoutSent",
      "discriminator": [
        118,
        83,
        220,
        84,
        61,
        77,
        124,
        10
      ]
    },
    {
      "name": "roundOpened",
      "discriminator": [
        99,
        173,
        228,
        72,
        142,
        57,
        109,
        178
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "invalidMemberCount",
      "msg": "N outside 2..=32"
    },
    {
      "code": 6001,
      "name": "invalidContribution",
      "msg": "C == 0"
    },
    {
      "code": 6002,
      "name": "invalidPeriod",
      "msg": "period not allowed in this build"
    },
    {
      "code": 6003,
      "name": "invalidGrace",
      "msg": "grace_secs > period_secs"
    },
    {
      "code": 6004,
      "name": "invalidBond",
      "msg": "bond > N×C"
    },
    {
      "code": 6005,
      "name": "mathOverflow",
      "msg": "checked arithmetic failed"
    },
    {
      "code": 6006,
      "name": "notOrganizer",
      "msg": "signer is not circle.organizer"
    },
    {
      "code": 6007,
      "name": "circleNotForming",
      "msg": "action requires Forming"
    },
    {
      "code": 6008,
      "name": "circleNotActive",
      "msg": "action requires Active"
    },
    {
      "code": 6009,
      "name": "circleFull",
      "msg": "no free seat"
    },
    {
      "code": 6010,
      "name": "notInvited",
      "msg": "InviteOnly without invite"
    },
    {
      "code": 6011,
      "name": "invalidTokenAccount",
      "msg": "wrong mint/owner or frozen"
    },
    {
      "code": 6012,
      "name": "notReadyToActivate",
      "msg": "joined_mask != full(N)"
    },
    {
      "code": 6013,
      "name": "notExpectedThisRound",
      "msg": "member not in expected_mask"
    },
    {
      "code": 6014,
      "name": "alreadyResolved",
      "msg": "paid/covered/defaulted already"
    },
    {
      "code": 6015,
      "name": "roundNotCollecting",
      "msg": "round status != Collecting"
    },
    {
      "code": 6016,
      "name": "graceNotOver",
      "msg": "now <= deadline + grace"
    },
    {
      "code": 6017,
      "name": "roundNotReady",
      "msg": "unresolved expected members remain"
    },
    {
      "code": 6018,
      "name": "drawNotRequested",
      "msg": "settle_draw without request"
    },
    {
      "code": 6019,
      "name": "drawTooEarly",
      "msg": "slot <= commit_slot"
    },
    {
      "code": 6020,
      "name": "drawWindowExpired",
      "msg": "slot > commit_slot + window"
    },
    {
      "code": 6021,
      "name": "drawWindowStillOpen",
      "msg": "re-request before expiry"
    },
    {
      "code": 6022,
      "name": "slotHashUnavailable",
      "msg": "no entry with slot >= commit_slot"
    },
    {
      "code": 6023,
      "name": "roundNotDrawn",
      "msg": "payout before a winner exists"
    },
    {
      "code": 6024,
      "name": "noEligibleMembers",
      "msg": "eligible set empty"
    },
    {
      "code": 6025,
      "name": "roundNotPaidOut",
      "msg": "open_next_round before payout"
    },
    {
      "code": 6026,
      "name": "tooEarlyForNextRound",
      "msg": "now < prev.deadline"
    },
    {
      "code": 6027,
      "name": "notClaimable",
      "msg": "circle not Completed/Cancelled"
    },
    {
      "code": 6028,
      "name": "wrongRound",
      "msg": "round account != circle.current_round"
    },
    {
      "code": 6029,
      "name": "coverOutOfOrder",
      "msg": "cover_missed target is not the lowest-index unresolved member"
    }
  ],
  "types": [
    {
      "name": "bondClaimed",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "amount",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "circle",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "version",
            "type": "u8"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "vaultBump",
            "type": "u8"
          },
          {
            "name": "organizer",
            "type": "pubkey"
          },
          {
            "name": "circleId",
            "type": "u64"
          },
          {
            "name": "mint",
            "type": "pubkey"
          },
          {
            "name": "vault",
            "type": "pubkey"
          },
          {
            "name": "metadataHash",
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          },
          {
            "name": "maxMembers",
            "type": "u8"
          },
          {
            "name": "contribution",
            "type": "u64"
          },
          {
            "name": "bond",
            "type": "u64"
          },
          {
            "name": "periodSecs",
            "type": "u32"
          },
          {
            "name": "graceSecs",
            "type": "u32"
          },
          {
            "name": "drawMode",
            "type": {
              "defined": {
                "name": "drawMode"
              }
            }
          },
          {
            "name": "joinMode",
            "type": {
              "defined": {
                "name": "joinMode"
              }
            }
          },
          {
            "name": "status",
            "type": {
              "defined": {
                "name": "circleStatus"
              }
            }
          },
          {
            "name": "currentRound",
            "type": "u8"
          },
          {
            "name": "joinedMask",
            "type": "u64"
          },
          {
            "name": "wonMask",
            "type": "u64"
          },
          {
            "name": "defaultedMask",
            "type": "u64"
          },
          {
            "name": "bondsHeld",
            "type": "u64"
          },
          {
            "name": "potHeld",
            "type": "u64"
          },
          {
            "name": "createdAt",
            "type": "i64"
          },
          {
            "name": "activatedAt",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "circleActivated",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "activatedAt",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "circleCancelled",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "circleCompleted",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "rounds",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "circleCreated",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "organizer",
            "type": "pubkey"
          },
          {
            "name": "mint",
            "type": "pubkey"
          },
          {
            "name": "maxMembers",
            "type": "u8"
          },
          {
            "name": "contribution",
            "type": "u64"
          },
          {
            "name": "bond",
            "type": "u64"
          },
          {
            "name": "periodSecs",
            "type": "u32"
          },
          {
            "name": "graceSecs",
            "type": "u32"
          },
          {
            "name": "drawMode",
            "type": {
              "defined": {
                "name": "drawMode"
              }
            }
          },
          {
            "name": "joinMode",
            "type": {
              "defined": {
                "name": "joinMode"
              }
            }
          },
          {
            "name": "metadataHash",
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          }
        ]
      }
    },
    {
      "name": "circleStatus",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "forming"
          },
          {
            "name": "active"
          },
          {
            "name": "completed"
          },
          {
            "name": "cancelled"
          }
        ]
      }
    },
    {
      "name": "contributionMade",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "amount",
            "type": "u64"
          },
          {
            "name": "late",
            "type": "bool"
          },
          {
            "name": "collected",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "drawMethod",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "lottery"
          },
          {
            "name": "rotation"
          },
          {
            "name": "sole"
          },
          {
            "name": "fallback"
          }
        ]
      }
    },
    {
      "name": "drawMode",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "lottery"
          },
          {
            "name": "rotation"
          }
        ]
      }
    },
    {
      "name": "drawRequested",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "eligibleMask",
            "type": "u64"
          },
          {
            "name": "requestSlot",
            "type": "u64"
          },
          {
            "name": "commitSlot",
            "type": "u64"
          },
          {
            "name": "attempt",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "drawSettled",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "winnerIndex",
            "type": "u8"
          },
          {
            "name": "method",
            "type": {
              "defined": {
                "name": "drawMethod"
              }
            }
          },
          {
            "name": "eligibleMask",
            "type": "u64"
          },
          {
            "name": "entropySlot",
            "type": "u64"
          },
          {
            "name": "entropy",
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          },
          {
            "name": "randomness",
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          }
        ]
      }
    },
    {
      "name": "invite",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "invitee",
            "type": "pubkey"
          },
          {
            "name": "createdAt",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "inviteCreated",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "invitee",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "joinMode",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "open"
          },
          {
            "name": "inviteOnly"
          }
        ]
      }
    },
    {
      "name": "member",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "status",
            "type": {
              "defined": {
                "name": "memberStatus"
              }
            }
          },
          {
            "name": "bondRemaining",
            "type": "u64"
          },
          {
            "name": "contributionsPaid",
            "type": "u8"
          },
          {
            "name": "coveredCount",
            "type": "u8"
          },
          {
            "name": "lateCount",
            "type": "u8"
          },
          {
            "name": "wonRound",
            "type": "u8"
          },
          {
            "name": "joinedAt",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "memberDefaulted",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "forfeited",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "memberJoined",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "bond",
            "type": "u64"
          },
          {
            "name": "joinedCount",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "memberLeft",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "refunded",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "memberStatus",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "active"
          },
          {
            "name": "defaulted"
          }
        ]
      }
    },
    {
      "name": "missedCovered",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "wallet",
            "type": "pubkey"
          },
          {
            "name": "index",
            "type": "u8"
          },
          {
            "name": "amount",
            "type": "u64"
          },
          {
            "name": "partial",
            "type": "bool"
          }
        ]
      }
    },
    {
      "name": "payoutSent",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "winner",
            "type": "pubkey"
          },
          {
            "name": "amount",
            "type": "u64"
          },
          {
            "name": "destination",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "round",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "number",
            "type": "u8"
          },
          {
            "name": "status",
            "type": {
              "defined": {
                "name": "roundStatus"
              }
            }
          },
          {
            "name": "opensAt",
            "type": "i64"
          },
          {
            "name": "deadline",
            "type": "i64"
          },
          {
            "name": "expectedMask",
            "type": "u64"
          },
          {
            "name": "paidMask",
            "type": "u64"
          },
          {
            "name": "coveredMask",
            "type": "u64"
          },
          {
            "name": "collected",
            "type": "u64"
          },
          {
            "name": "eligibleMask",
            "type": "u64"
          },
          {
            "name": "drawMethod",
            "type": {
              "defined": {
                "name": "drawMethod"
              }
            }
          },
          {
            "name": "drawAttempts",
            "type": "u8"
          },
          {
            "name": "requestSlot",
            "type": "u64"
          },
          {
            "name": "commitSlot",
            "type": "u64"
          },
          {
            "name": "entropySlot",
            "type": "u64"
          },
          {
            "name": "entropy",
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          },
          {
            "name": "winnerIndex",
            "type": "u8"
          },
          {
            "name": "pot",
            "type": "u64"
          },
          {
            "name": "settledAt",
            "type": "i64"
          },
          {
            "name": "paidAt",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "roundOpened",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "circle",
            "type": "pubkey"
          },
          {
            "name": "roundNumber",
            "type": "u8"
          },
          {
            "name": "opensAt",
            "type": "i64"
          },
          {
            "name": "deadline",
            "type": "i64"
          },
          {
            "name": "expectedMask",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "roundStatus",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "collecting"
          },
          {
            "name": "drawRequested"
          },
          {
            "name": "drawn"
          },
          {
            "name": "paidOut"
          }
        ]
      }
    }
  ]
};
