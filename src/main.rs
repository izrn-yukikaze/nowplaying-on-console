use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

// メディア種別コード
const MUSIC: i32 = 1;

// 再生ステータスコード
const PLAYING: i32 = 4;

fn main() -> windows::core::Result<()> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.join()?;
    let session = manager.GetCurrentSession()?;

    // 再生中のメディアが「音楽」でなければ何も出力せずに終了
    let media_type = session.GetPlaybackInfo()?.PlaybackType();
    match media_type {
        Ok(type_code) => {
            if type_code.Value()?.0 != MUSIC {
                return Ok(());
            }
        },
        Err(_) => {
            return Ok(());
        }
    }

    let status = session.GetPlaybackInfo()?.PlaybackStatus()?;
    // 「再生中」でなければ何も出力せずに終了
    if status.0 != PLAYING {
        return Ok(());
    }

    // 楽曲名とアーティスト名を取得、出力
    let props = session.TryGetMediaPropertiesAsync()?.join()?;
    let title = props.Title()?.to_string_lossy();
    let artist = props.Artist()?.to_string_lossy();
    println!("NowPlaying: {} - {}", title, artist);

    Ok(())
}
