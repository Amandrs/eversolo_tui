use serde::Deserialize;

pub trait PlayInfo {
    fn song(&self) -> String;
    fn artist(&self) -> String;
    fn album(&self) -> String;
}

#[derive(Debug, Deserialize)]
// https://serde.rs/container-attrs.htmlnt
pub struct DeviceState {
    pub state: u8, // 0 idle , 3 playing , 4 paused
    //#[serde(rename = "deviceInfo")]
    //pub device_info: DeviceInfo,
    #[serde(rename = "playingMusic")]
    pub playing_music: PlayingMusic,
    pub position: i32,
    pub duration: i32,
    #[serde(rename = "everSoloPlayInfo")]
    pub eversolo_play_info: EverSoloPlayInfo,
    #[serde(rename = "volumeData")]
    pub volume_data: VolumeData,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayingMusic {
    #[serde(rename = "title")]
    pub song: String,
    pub artist: String,
    pub album: String,
    pub stream_id: Option<String>,
}

impl PlayInfo for PlayingMusic {
    fn song(&self) -> String {
        self.song.clone()
    }

    fn artist(&self) -> String {
        self.artist.clone()
    }

    fn album(&self) -> String {
        self.album.clone()
    }
}

#[derive(Debug, Deserialize)]
pub struct EverSoloPlayInfo {
    #[serde(rename = "everSoloPlayAudioInfo")]
    pub eversolo_play_audio_info: EverSoloPlayAudioInfo,
    // #[serde(rename = "everSoloBtInInfo")]
    // pub eversolo_bt_in_info: EverSoloBtInInfo,
}

#[derive(Debug, Deserialize)]
pub struct EverSoloPlayAudioInfo {
    #[serde(rename = "songName")]
    pub song: Option<String>,
    #[serde(rename = "artistName")]
    pub artist: Option<String>,
    #[serde(rename = "albumName")]
    pub album: Option<String>,
}

impl PlayInfo for EverSoloPlayAudioInfo {
    fn song(&self) -> String {
        self.song.as_ref().unwrap_or(&"Song".to_string()).clone()
    }

    fn artist(&self) -> String {
        self.artist
            .as_ref()
            .unwrap_or(&"Artist".to_string())
            .clone()
    }

    fn album(&self) -> String {
        self.album.as_ref().unwrap_or(&"Album".to_string()).clone()
    }
}

// #[derive(Debug, Deserialize)]
// pub struct EverSoloBtInInfo {
//     #[serde(rename = "audioTitle")]
//     pub song: String,
//     #[serde(rename = "audioArtist")]
//     pub artist: String,
//     #[serde(rename = "audioAlbum")]
//     pub album: String,
// }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeData {
    pub max_volume: usize,
    #[serde(rename = "currenttVolume")] // TYPO in their API
    pub current_volume: usize,
    pub min_volume: usize,
    pub is_mute: bool,
    #[serde(rename = "intputTag")] // TYPO in their API
    pub input_tag: String,
}

// -------------------

#[derive(Debug, Deserialize)]
pub struct DeviceModel {
    pub model: String,
    #[serde(rename = "deviceName")]
    pub name: String,
    pub firmware: String,
}

impl Default for DeviceModel {
    fn default() -> Self {
        Self {
            name: "NA".to_string(),
            firmware: "--".to_string(),
            model: "NA".to_string(),
        }
    }
}

// -------------------

#[cfg(test)]
mod tests {
    use crate::device::DeviceState;

    #[test]
    fn test_state_deserialize() {
        let d = r#"
          { "state": 3, "updateQueue": 0, "position": 0, "duration": 0, "trackIndex": -1, "appcode": 7928, "loopModel": 3, "mqaMode": 0, "currentOutput": -1, "isSeeAlbumAndArtist": true, "functionFlag": 1, "playQueueChangedTime": 1769780144129, "hasSearchLyric": false, "hasLyric": false, "neteaseLoginState": false, "hasPlayMode": true, "hasPlayQueue": true, "hasFavor": true, "playingMusic": { "id": 26403, "type": 1, "replayGain": "", "title": "Sabsylma (What's Your Name-)", "artist": "Zap Mama", "album": "Sabsylma", "extension": "flac", "hasNextPlay": true, "hasLastPlay": true, "favor": false, "audioType": 0, "artistIds": "10001301", "albumId": 1659, "channels": 2, "sampleRate": "44.1 kHz", "sampleRateNumber": "44100", "bitrate": "878,10 Kbps", "bits": "16", "fileSize": "25,35 MB" }, "playType": 1, "vuDisplayMode": -1, "spDisplayMode": -2, "hasDspSetting": false, "hasSubSetting": false, "dspActive": false, "hasEQSetting": false, "eqActive": false, "subActive": false, "everSoloPlayInfo": { "canChangePlayMode": false, "canFavor": false, "currentPosition": 0, "dlnaPlayFrom": -1, "duration": 0, "everSoloPlayAudioInfo": { "audioBitrate": 0, "audioBitsPerSample": 0, "audioChannels": 0, "audioSampleRate": 0, "audioUrl": "", "isFavor": false, "mId": "", "qualityIcon": "", "songId": "", "steamingMode": 0 }, "everSoloPlayOutputInfo": { "outPutBits": 0, "outPutChannels": 2, "outPutDecodec": "PCM", "outPutMqaType": 0, "outPutSampleRate": 48000 }, "iShowAlbumIcon": false, "iShowCurrentPosition": false, "iShowDuration": false, "iShowVu": true, "isCanChangePlayStatus": false, "isCanLastPlay": false, "isCanNextPlay": false, "isCanSeek": false, "isCanShowMode": false, "isCanShowPlayQueue": false, "isCanShowSeekBar": false, "isHasDSP": false, "isHasSpectrum": false, "isLMS": false, "isMultRoom": false, "isOpenApp": false, "isOutInfoEnabel": true, "isQQ": false, "isVuMode": true, "outType": 0, "playMode": 0, "playStatus": 1, "playType": 1, "playTypeBitmapLight": { "mDensity": 320, "mHeight": 88, "mNativePtr": 492239813392, "mRecycled": false, "mRequestPremultiplied": true, "mWidth": 88 }, "playTypeSub": 0, "playTypeSubtitle": "Entrée USB-C", "souceType": 1, "isQPlay": false, "isHasSub": false, "icon": "/SystemSettings/getItemSettingIcon?iconName=musicplay_logo_usb.png", "icon_light": "/SystemSettings/getItemSettingIcon?iconName=play_device_input_cover_usb_light.png", "icon_dark": "/SystemSettings/getItemSettingIcon?iconName=play_device_input_cover_usb_dark.png" }, "volumeData": { "maxVolume": 200, "currenttVolume": 184, "minVolume": 0, "isNumberVolume": false, "mMargin": 2, "isMute": false, "type": 1, "volumeTag": "RCA", "intputIcon": "/SystemSettings/getItemSettingIcon?iconName=USB.png", "intputTag": "USB-USB", "volumeType": 1, "sacdArea": 1, "display": "-8.0 dB", "version": "v1.5.60", "language": "fr", "isDsdOut": false, "isLock": false, "isVolumeEnable": true }, "deviceInfo": { "sacdArea": 1, "version": "v1.5.60", "deviceName": "DMP-A6", "model": "DMP-A6", "net_mac": "80:0a:80:5d:3e:92", "language": "fr" } }
    "#;
        let r: DeviceState = serde_json::from_str(d).unwrap();
        //println!("{:?}", r);
        assert_eq!(r.state, 3);
        assert_eq!(r.duration, 0);
        assert_eq!(r.volume_data.current_volume, 184);
        assert_eq!(r.volume_data.is_mute, false);
        assert!(r.volume_data.input_tag.contains("USB"));
        assert!(r.playing_music.song.contains("Name"));
    }

    use serde_json::Value;

    #[test]
    fn test_cant_get_state() {
        let a = r#"
        { "state": 4, "updateQueue": 0, "position": 0, "duration": 0, "trackIndex": -1, "appcode": 7928, "loopModel": 3, "mqaMode": 0, "currentOutput": -1, "isSeeAlbumAndArtist": true, "functionFlag": 1, "playQueueChangedTime": 1769780143969, "hasSearchLyric": false, "hasLyric": false, "neteaseLoginState": false, "hasPlayMode": true, "hasPlayQueue": true, "hasFavor": true, "playingMusic": { "id": 26402, "type": 1, "replayGain": "", "title": "Furahi", "artist": "Zap Mama", "album": "Sabsylma", "extension": "flac", "hasNextPlay": true, "hasLastPlay": true, "favor": false, "audioType": 0, "artistIds": "10001301", "albumId": 1659, "channels": 2, "sampleRate": "44.1 kHz", "sampleRateNumber": "44100", "bitrate": "911,99 Kbps", "bits": "16", "fileSize": "32,07 MB" }, "playType": 4, "vuDisplayMode": -1, "spDisplayMode": -2, "hasDspSetting": false, "hasSubSetting": false, "dspActive": false, "hasEQSetting": false, "eqActive": false, "subActive": false, "everSoloPlayInfo": { "canChangePlayMode": false, "canFavor": false, "currentPosition": 0, "dlnaPlayFrom": -1, "duration": -1, "everSoloBtInInfo": { "audioAlbum": "", "audioArtist": "", "audioCurrentPosition": 0, "audioDecodec": "LDAC", "audioDuration": -1, "audioSampleRate": 48000, "audioTitle": "", "connectBTName": "arch", "isInitBt": false, "localBtMac": "00025B00FF04", "localBtName": "DAC-Z8", "localBtVersion": "V0.1", "playStaus": 2 }, "everSoloPlayAudioInfo": { "albumName": "", "artistName": "", "audioBitrate": 0, "audioBitsPerSample": 0, "audioChannels": 0, "audioSampleRate": 0, "audioUrl": "", "isFavor": false, "mId": "", "qualityIcon": "", "songId": "", "songName": "", "steamingMode": 0 }, "everSoloPlayOutputInfo": { "outPutBits": 0, "outPutChannels": 0, "outPutDecodec": "LDAC", "outPutMqaType": 0, "outPutSampleRate": 48000 }, "iShowAlbumIcon": true, "iShowCurrentPosition": false, "iShowDuration": false, "iShowVu": true, "isCanChangePlayStatus": true, "isCanLastPlay": true, "isCanNextPlay": true, "isCanSeek": false, "isCanShowMode": false, "isCanShowPlayQueue": false, "isCanShowSeekBar": false, "isHasDSP": false, "isHasSpectrum": false, "isLMS": false, "isMultRoom": false, "isOpenApp": false, "isOutInfoEnabel": true, "isQQ": false, "isVuMode": false, "outType": 0, "playMode": 0, "playStatus": 2, "playType": 4, "playTypeBitmapLight": { "mDensity": 320, "mHeight": 88, "mNativePtr": 501457235152, "mRecycled": false, "mRequestPremultiplied": true, "mWidth": 88 }, "playTypeSub": 0, "playTypeSubtitle": "DAC-Z8(arch)", "souceType": 4, "isQPlay": false, "isHasSub": false }, "volumeData": { "maxVolume": 200, "currenttVolume": 158, "minVolume": 0, "isNumberVolume": false, "mMargin": 2, "isMute": false, "type": 1, "volumeTag": "RCA", "intputIcon": "/SystemSettings/getItemSettingIcon?iconName=BT.png", "intputTag": "BT-BT", "volumeType": 1, "sacdArea": 1, "display": "-21.0 dB", "version": "v1.5.60", "language": "fr", "isDsdOut": false, "isLock": false, "isVolumeEnable": true }, "deviceInfo": { "sacdArea": 1, "version": "v1.5.60", "deviceName": "DMP-A6", "model": "DMP-A6", "net_mac": "80:0a:80:5d:3e:92", "language": "fr" } }
        "#;

        let state: DeviceState = serde_json::from_str(a).unwrap();
        assert_eq!(state.duration, 0);
        let value: Value = serde_json::from_str(a).unwrap();
        assert_eq!(value["everSoloPlayInfo"]["duration"], -1); // incoherent
    }

    #[test]
    fn test_bt_play() {
        let text = std::fs::read_to_string("tests/bt_play.json").unwrap();

        let state: DeviceState = serde_json::from_str(text.as_str()).unwrap();

        println!("{:?}", state);
        assert!(
            state
                .eversolo_play_info
                .eversolo_play_audio_info
                .artist
                .unwrap()
                .contains("Moderne")
        );
        assert!(
            state
                .eversolo_play_info
                .eversolo_play_audio_info
                .song
                .unwrap()
                .contains("Epstein")
        );
    }

    #[test]
    fn test_usb_play() {
        let text = std::fs::read_to_string("tests/usb_play.json").unwrap();

        let state: DeviceState = serde_json::from_str(text.as_str()).unwrap();

        println!("{:?}", state);
        assert!(
            state
                .eversolo_play_info
                .eversolo_play_audio_info
                .artist
                .is_none()
        );
        assert!(
            state
                .eversolo_play_info
                .eversolo_play_audio_info
                .song
                .is_none()
        );
    }

    #[test]
    fn test_airplay_play() {
        let text = std::fs::read_to_string("tests/airplay_getstate.json").unwrap();

        let state: DeviceState = serde_json::from_str(text.as_str()).unwrap();

        println!("{:?}", state);
        assert_eq!(state.position, -1);
    }
}
