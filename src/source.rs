use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Input {
    pub name: String,
    pub tag: String,
    pub index: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Output {
    pub name: String,
    pub tag: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OutputInfo {
    pub title: String,
    pub format: String,
    pub sample_rate: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InputOutputList {
    pub input_index: usize,
    pub input_data: Vec<Input>,
    pub output_index: usize,
    pub output_data: Vec<Output>,
    pub output_info: OutputInfo,
}

// -------------------

#[derive(Debug, Deserialize)]
pub struct App {
    pub label: String,
    #[serde(rename = "packageName")]
    pub package_name: String,
}

// Todo: transform into vec directly - search into serde
#[derive(Debug, Deserialize)]
pub struct Apps {
    pub apps: Vec<App>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_io_deserialize() {
        let d = r#"
      {
      "status": 200,
      "isSupportHideInput": true,
      "hideInputTag": "",
      "inputData": [
        {
          "name": "Lecteur interne",
          "historyName": "Lecteur interne",
          "tag": "XMOS",
          "isEdit": false,
          "index": 0,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=XMOS.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=XMOS_select.png"
        },
        {
          "name": "Entrée Bluetooth",
          "historyName": "Entrée Bluetooth",
          "tag": "BT",
          "isEdit": false,
          "index": 1,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=BT.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=BT_select.png"
        },
        {
          "name": "Entrée USB-C",
          "historyName": "Entrée USB-C",
          "tag": "USB",
          "isEdit": false,
          "index": 2,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=USB.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=USB_select.png"
        },
        {
          "name": "Entrée Optique",
          "historyName": "Entrée Optique",
          "tag": "SPDIF",
          "isEdit": false,
          "index": 3,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=SPDIF.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=SPDIF_select.png"
        },
        {
          "name": "Entrée Coaxiale",
          "historyName": "Entrée Coaxiale",
          "tag": "RCA",
          "isEdit": false,
          "index": 4,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=RCA.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=RCA_select.png"
        }
      ],
      "inputIndex": 0,
      "outputData": [
        {
          "name": "Sortie BAL-XLR",
          "tag": "XLR",
          "enable": true,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_XLR.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_XLR_select.png"
        },
        {
          "name": "Sortie RCA",
          "tag": "RCA",
          "enable": true,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_RCA0.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_RCA0_select.png"
        },
        {
          "name": "XLR/RCA",
          "tag": "XLRRCA",
          "enable": true,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_XLR_RCA.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_XLR_RCA_select.png"
        },
        {
          "name": "HDMI",
          "tag": "HDMI",
          "enable": true,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_HDMI.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_HDMI_select.png"
        },
        {
          "name": "Sortie OPT/COAX",
          "tag": "SPDIF",
          "enable": true,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_SPDIF.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_SPDIF_select.png"
        },
        {
          "name": "USB DAC",
          "tag": "USB",
          "enable": false,
          "icon": "/SystemSettings/getItemSettingIcon?iconName=out_USB.png",
          "selecticon": "/SystemSettings/getItemSettingIcon?iconName=out_USB_select.png"
        }
      ],
      "outputInfo": {
        "vidPid": "",
        "name": "",
        "format": "PCM 32bit,MQA,DSD512",
        "sampleRate": "768000 Hz",
        "infolist": [
          {
            "title": "Format：",
            "value": "PCM 32bit,MQA,DSD512"
          },
          {
            "title": "Taux d'échantillonnage maximum：",
            "value": "768000 Hz"
          }
        ],
        "isConnect": true,
        "setUrl": "/SystemSettings/audioSettings/getXlrOutputOption",
        "title": "Sortie XLR/RCA",
        "option": 3
      },
      "outputIndex": 1
    }
      "#;
        let r: InputOutputList = serde_json::from_str(d).unwrap();
        assert_eq!(r.input_index, 0);
        assert_eq!(r.output_index, 1);
        assert_eq!(r.input_data[0].index, 0);
        assert_eq!(r.input_data[0].tag, "XMOS");
        assert_eq!(r.output_data[1].tag, "RCA");
        assert!(r.output_info.format.contains("PCM"));
        assert!(r.output_info.sample_rate.contains("Hz"));
    }
}
