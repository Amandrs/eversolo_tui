use tracing::{trace, warn};

use color_eyre::eyre::{Result, bail};

use reqwest;
use std::any::type_name;
use std::time::Duration;

use crate::device::{DeviceModel, DeviceState};
use crate::source::{Apps, InputOutputList};

#[derive(Debug)]
pub struct Api {
    ip: String,
    port: String,
    client: reqwest::Client,
    remote_control_url: String,
    music_control_url: String,
    control_center_url: String,
}

impl Api {
    pub fn new(ip: &str, port: &str, timeout: Duration) -> Result<Api> {
        match reqwest::Client::builder()
            .timeout(timeout)
            //.retry(retry_policy) # Default
            .build()
        {
            Ok(client) => Ok(Self {
                ip: ip.to_string(),
                port: port.to_string(),
                client,
                remote_control_url: "/ZidooControlCenter/RemoteControl/".to_string(),
                control_center_url: "/ControlCenter/".to_string(),
                music_control_url: "/ZidooMusicControl/v2/".to_string(),
            }),
            Err(e) => bail!("Can't create reqwest client for API interrogation {:?}", e),
        }
    }

    fn build_url(&self, ctrl: &str, arg: &str) -> String {
        format!("http://{}:{}{}{}", self.ip, self.port, ctrl, arg)
    }

    /// Generic method to make GET requests and parse JSON response
    async fn get_json<T>(&self, url: &str) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let res = self.client.get(url).send().await?;
        match res.json::<T>().await {
            Ok(data) => {
                trace!("Parsed JSON type {:?}", type_name::<T>());
                Ok(data)
            }
            Err(e) => {
                warn!("Failled to parse JSON response: {:?}", e);
                bail!("Failed to parse JSON response: {:?}", e)
            }
        }
    }

    /// Generic method to make GET requests that return no response body
    async fn get_void(&self, url: &str) -> Result<()> {
        let res = self.client.get(url).send().await?;
        match res.error_for_status() {
            Ok(_) => {
                trace!("Request successful {}", url);
                Ok(())
            }
            Err(e) => {
                warn!("Request failed: {:?}", e);
                bail!("Request failed")
            }
        }
    }

    pub async fn get_input_output_sources(&self) -> Result<InputOutputList> {
        let url = self.build_url(&self.music_control_url, "getInputAndOutputList");
        self.get_json(&url).await
    }

    pub async fn next_input(&self, tag: &str) -> Result<InputOutputList> {
        let url = self.build_url(
            &self.music_control_url,
            format!("setInputList?tag={}", tag).as_str(),
        );
        self.get_json(&url).await
    }

    pub async fn next_output(&self, tag: &str) -> Result<InputOutputList> {
        let url = self.build_url(
            &self.music_control_url,
            format!("setOutInputList?tag={}", tag).as_str(),
        );
        self.get_json(&url).await
    }

    pub async fn get_state(&self) -> Result<DeviceState> {
        let url = self.build_url(&self.music_control_url, "getState");
        self.get_json(&url).await
    }

    pub async fn get_model(&self) -> Result<DeviceModel> {
        let url = self.build_url(&self.control_center_url, "getModel");
        self.get_json(&url).await
    }

    // --------------- SOUND

    pub async fn mute(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "setMuteVolume");
        self.get_void(&url).await
    }

    pub async fn volume_up(&self) -> Result<()> {
        let url = self.build_url(&self.remote_control_url, "sendkey?key=Key.VolumeUp");
        self.get_void(&url).await
    }

    pub async fn volume_down(&self) -> Result<()> {
        let url = self.build_url(&self.remote_control_url, "sendkey?key=Key.VolumeDown");
        self.get_void(&url).await
    }

    // --------------- SCREEN

    pub async fn toggle_screen(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "setPowerOption?tag=screen");
        self.get_void(&url).await
    }

    // Shuffle all library (like PlayAtWill)
    pub async fn change_to_internal_player(&self) -> Result<()> {
        let url = self.build_url(
            &self.music_control_url,
            "playStreamingHeartListeningMusicList",
        );
        self.get_void(&url).await
    }

    // RadioParadise
    pub async fn change_to_radioparadise_player(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "playRPStation");
        self.get_void(&url).await
    }

    // Listen at Will
    pub async fn change_to_listen_at_will_player(&self) -> Result<()> {
        let url = self.build_url(
            &self.control_center_url,
            "Apps/openApp?packageName=com.eversolo.listen.app",
        );
        self.get_void(&url).await
    }

    // --------------- PLAYER
    pub async fn play_or_pause(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "playOrPause");
        self.get_void(&url).await
    }

    pub async fn play_next(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "playNext");
        self.get_void(&url).await
    }

    pub async fn get_apps(&self) -> Result<Apps> {
        let url = self.build_url(&self.control_center_url, "Apps/getApps");
        self.get_json(&url).await
    }

    pub async fn power_off(&self) -> Result<()> {
        let url = self.build_url(&self.music_control_url, "setPowerOption?tag=poweroff");
        self.get_void(&url).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito;

    #[test]
    fn test_build_url() {
        let api = Api::new("1.2", "3", Duration::from_millis(100)).unwrap();
        //     api.build_url(api.music_control_url.as_str(), "getInputAndOutputList")
        let url = api.build_url(&api.music_control_url, "getInputAndOutputList");
        assert_eq!(
            url,
            "http://1.2:3/ZidooMusicControl/v2/getInputAndOutputList"
        );
    }

    #[tokio::test]
    async fn test_get_input_output_sources() {
        let body = r#"
{"status":200,"isSupportHideInput":true,"hideInputTag":"","inputData":[{"name":"Lecteur interne","historyName":"Lecteur interne","tag":"XMOS","isEdit":false,"index":0,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=XMOS.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=XMOS_select.png"},{"name":"Entrée Bluetooth","historyName":"Entrée Bluetooth","tag":"BT","isEdit":false,"index":1,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=BT.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=BT_select.png"},{"name":"Entrée USB-C","historyName":"Entrée USB-C","tag":"USB","isEdit":false,"index":2,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=USB.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=USB_select.png"},{"name":"Entrée Optique","historyName":"Entrée Optique","tag":"SPDIF","isEdit":false,"index":3,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=SPDIF.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=SPDIF_select.png"},{"name":"Entrée Coaxiale","historyName":"Entrée Coaxiale","tag":"RCA","isEdit":false,"index":4,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=RCA.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=RCA_select.png"}],"inputIndex":0,"outputData":[{"name":"Sortie BAL-XLR","tag":"XLR","enable":true,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_XLR.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_XLR_select.png"},{"name":"Sortie RCA","tag":"RCA","enable":true,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_RCA0.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_RCA0_select.png"},{"name":"XLR\/RCA","tag":"XLRRCA","enable":true,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_XLR_RCA.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_XLR_RCA_select.png"},{"name":"HDMI","tag":"HDMI","enable":true,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_HDMI.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_HDMI_select.png"},{"name":"Sortie OPT\/COAX","tag":"SPDIF","enable":true,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_SPDIF.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_SPDIF_select.png"},{"name":"USB DAC","tag":"USB","enable":false,"icon":"\/SystemSettings\/getItemSettingIcon?iconName=out_USB.png","selecticon":"\/SystemSettings\/getItemSettingIcon?iconName=out_USB_select.png"}],"outputInfo":{"vidPid":"","name":"","format":"PCM 32bit,MQA,DSD512","sampleRate":"768000 Hz","infolist":[{"title":"Format：","value":"PCM 32bit,MQA,DSD512"},{"title":"Taux d'échantillonnage maximum：","value":"768000 Hz"}],"isConnect":true,"setUrl":"\/SystemSettings\/audioSettings\/getXlrOutputOption","title":"Sortie XLR\/RCA","option":3},"outputIndex":1}
        "#;
        let opts = mockito::ServerOpts {
            host: "127.0.0.1",
            port: 9530,
            ..Default::default()
        };
        let mut server = mockito::Server::new_with_opts(opts);

        server
            .mock("GET", "/ZidooMusicControl/v2/getInputAndOutputList")
            .with_header("content-type", "application/json")
            .with_status(200)
            .with_body(body)
            .create();

        let api = Api::new("127.0.0.1", "9530", Duration::from_millis(100)).unwrap();
        let res = api.get_input_output_sources().await.unwrap();
        assert_eq!(res.output_index, 1);
        assert_eq!(res.output_data.len(), 6);
        assert_eq!(res.input_data.len(), 5);
    }

    #[tokio::test]
    async fn test_get_apps() {
        let body = r#"
{"status":200,"apps":[{"label":"Assistant d'Installation","packageName":"com.zidoo.setupwizard","versionName":"1.0.13","versionCode":1203,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"CD Ripper","packageName":"com.eversolo.cdriper","versionName":"1.0","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Chrome","packageName":"com.android.chrome","versionName":"81.0.4044.138","versionCode":404413800,"firstInstallTime":1756459572080,"isCanOpen":true,"isSystemApp":false,"isCanUninstall":true},{"label":"CD Player","packageName":"com.eversolo.eversolocd","versionName":"1.0","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"EQ","packageName":"com.eversolo.eq","versionName":"1.0","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Lecteur de musique","packageName":"com.zidoo.streamer","versionName":"7.2.28","versionCode":7928,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Listen at Will","packageName":"com.eversolo.listen.app","versionName":"1.0","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"My Favorites","packageName":"com.eversolo.mycollection.app","versionName":"1.0","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Mettre à jour","packageName":"com.zidoo.ota.update","versionName":"1.6.3","versionCode":163,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Room Correction","packageName":"com.eversolo.eversolodrc","versionName":"1.0.1","versionCode":1,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"RP","packageName":"com.earthflare.anddroid.radioparadisewidget","versionName":"4.6.6","versionCode":1094,"firstInstallTime":1758727407692,"isCanOpen":true,"isSystemApp":false,"isCanUninstall":true},{"label":"Réglages","packageName":"com.eversolo.setting","versionName":"1.0.67","versionCode":67,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false},{"label":"Traçage système","packageName":"com.android.traceur","versionName":"1.0","versionCode":2,"firstInstallTime":1230768000000,"isCanOpen":true,"isSystemApp":true,"isCanUninstall":false}]}
        "#;
        let opts = mockito::ServerOpts {
            host: "127.0.0.1",
            port: 9529,
            ..Default::default()
        };
        let mut server = mockito::Server::new_with_opts(opts);

        server
            .mock("GET", "/ControlCenter/Apps/getApps")
            .with_header("content-type", "application/json")
            .with_status(200)
            .with_body(body)
            .create();

        let api = Api::new("127.0.0.1", "9529", Duration::from_millis(600)).unwrap();
        let apps = api.get_apps().await.unwrap();
        //println!("{:?}", apps);
        assert_eq!(apps.apps.len(), 13);
    }
}
