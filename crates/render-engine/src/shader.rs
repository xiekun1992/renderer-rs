use gl::types::*;
use std::ffi::CStr;
use std::ffi::c_char;

pub struct Shader {
    id: GLuint,
}

impl Shader {
    pub fn from_source(source: &CStr, kind: GLenum) -> Result<Shader, String> {
        let id = unsafe { gl::CreateShader(kind) };
        unsafe {
            gl::ShaderSource(id, 1, &source.as_ptr(), std::ptr::null());
            gl::CompileShader(id);
        }

        let mut success: GLint = 0;
        unsafe {
            gl::GetShaderiv(id, gl::COMPILE_STATUS, &mut success);
        }

        if success == 0 {
            let len = unsafe {
                let mut len: GLint = 0;
                gl::GetShaderiv(id, gl::INFO_LOG_LENGTH, &mut len);
                len
            };
            let msg = unsafe {
                let mut buffer: Vec<c_char> = Vec::with_capacity(len as usize);
                gl::GetShaderInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
                buffer.set_len(len as usize);
                String::from_utf8_unchecked(buffer.into_iter().map(|c| c as u8).collect())
            };
            unsafe { gl::DeleteShader(id) };
            return Err(msg);
        }

        Ok(Shader { id })
    }

    pub fn id(&self) -> GLuint {
        self.id
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe { gl::DeleteShader(self.id) };
    }
}

pub struct Program {
    id: GLuint,
}

impl Program {
    pub fn new(shaders: &[Shader]) -> Result<Program, String> {
        let id = unsafe { gl::CreateProgram() };
        for shader in shaders {
            unsafe { gl::AttachShader(id, shader.id()) };
        }
        unsafe { gl::LinkProgram(id) };

        let mut success: GLint = 0;
        unsafe {
            gl::GetProgramiv(id, gl::LINK_STATUS, &mut success);
        }

        if success == 0 {
            let len = unsafe {
                let mut len: GLint = 0;
                gl::GetProgramiv(id, gl::INFO_LOG_LENGTH, &mut len);
                len
            };
            let msg = unsafe {
                let mut buffer: Vec<c_char> = Vec::with_capacity(len as usize);
                gl::GetProgramInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
                buffer.set_len(len as usize);
                String::from_utf8_unchecked(buffer.into_iter().map(|c| c as u8).collect())
            };
            unsafe { gl::DeleteProgram(id) };
            return Err(msg);
        }

        Ok(Program { id })
    }

    pub fn id(&self) -> GLuint {
        self.id
    }

    pub fn use_program(&self) {
        unsafe { gl::UseProgram(self.id) };
    }

    pub fn set_uniform_matrix4(&self, name: &str, value: &[f32; 16]) {
        unsafe {
            let name_cstr = std::ffi::CString::new(name).unwrap();
            let loc = gl::GetUniformLocation(self.id, name_cstr.as_ptr());
            gl::UniformMatrix4fv(loc, 1, gl::FALSE, value.as_ptr());
        }
    }

    pub fn set_uniform_3f(&self, name: &str, v0: f32, v1: f32, v2: f32) {
        unsafe {
            let name_cstr = std::ffi::CString::new(name).unwrap();
            let loc = gl::GetUniformLocation(self.id, name_cstr.as_ptr());
            gl::Uniform3f(loc, v0, v1, v2);
        }
    }

    pub fn set_uniform_4f(&self, name: &str, v0: f32, v1: f32, v2: f32, v3: f32) {
        unsafe {
            let name_cstr = std::ffi::CString::new(name).unwrap();
            let loc = gl::GetUniformLocation(self.id, name_cstr.as_ptr());
            gl::Uniform4f(loc, v0, v1, v2, v3);
        }
    }

    pub fn set_uniform_1i(&self, name: &str, value: i32) {
        unsafe {
            let name_cstr = std::ffi::CString::new(name).unwrap();
            let loc = gl::GetUniformLocation(self.id, name_cstr.as_ptr());
            gl::Uniform1i(loc, value);
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id) };
    }
}

pub fn ortho(left: f32, right: f32, bottom: f32, top: f32) -> [f32; 16] {
    let mut result = [0.0f32; 16];
    result[0] = 2.0 / (right - left);
    result[5] = 2.0 / (top - bottom);
    result[10] = -1.0;
    result[12] = -(right + left) / (right - left);
    result[13] = -(top + bottom) / (top - bottom);
    result[15] = 1.0;
    result
}

pub static QUAD_VERTEX_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        layout (location = 0) in vec2 aPos;\n\
        uniform mat4 projection;\n\
        void main() {\n\
            gl_Position = projection * vec4(aPos, 0.0, 1.0);\n\
        }\0"
    )
};

pub static QUAD_FRAGMENT_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        out vec4 FragColor;\n\
        uniform vec4 color;\n\
        void main() {\n\
            FragColor = color;\n\
        }\0"
    )
};

pub static TEXT_VERTEX_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        layout (location = 0) in vec2 aPos;\n\
        layout (location = 1) in vec2 aTexCoord;\n\
        out vec2 TexCoord;\n\
        uniform mat4 projection;\n\
        void main() {\n\
            gl_Position = projection * vec4(aPos, 0.0, 1.0);\n\
            TexCoord = aTexCoord;\n\
        }\0"
    )
};

pub static TEXT_FRAGMENT_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        in vec2 TexCoord;\n\
        out vec4 FragColor;\n\
        uniform sampler2D textTexture;\n\
        uniform vec4 textColor;\n\
        void main() {\n\
            vec4 sampled = texture(textTexture, TexCoord);\n\
            FragColor = vec4(textColor.rgb, textColor.a * sampled.a);\n\
        }\0"
    )
};
